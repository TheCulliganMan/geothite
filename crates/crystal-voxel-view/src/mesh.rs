//! Pure authored-profile mesh construction for the optional voxel renderer.
pub(crate) fn lighthouse_pit_reveal_targets(frame: &VisualWorldFrame, foot: Vec3) -> Vec<Vec3> {
    modeled_dungeons::lighthouse_pit_reveal_targets(frame, foot)
}
pub(crate) fn lighthouse_stair_support(
    frame: &VisualWorldFrame,
    cell: bevy::prelude::UVec2,
    foot: bevy::prelude::Vec2,
    resolved: &[f32],
) -> Option<f32> {
    modeled_dungeons::lighthouse_stair_support(frame, cell, foot, resolved)
}
#[cfg(feature = "terrain-worker")]
#[path = "terrain_worker/mesh_wire.rs"]
pub(super) mod worker_wire;

pub(crate) mod atlas_art;
pub(crate) mod atlas_groves;
pub(crate) mod atlas_harbor;
mod atlas_houses;
mod atlas_promenade;
mod beacon_traces;
#[path = "mesh/mankato_boardwalk.rs"]
mod mankato_boardwalk;
#[path = "mesh/mankato_civic_paving.rs"]
mod mankato_civic_paving;
#[path="mesh/fair_waymark.rs"]
mod fair_waymark;
#[path = "mesh/house_shell.rs"]
mod house_shell;
#[path = "mesh/hull.rs"]
mod hull;
#[path = "mesh/live.rs"]
mod live;
#[path = "mesh/northstar.rs"]
mod northstar;
mod northstar_gyms;
mod indoor_steps;
pub(crate) mod northstar_room_relief;

#[path = "mesh/buoy_course.rs"]
mod buoy_course;
#[path = "mesh/ely_rock_rim.rs"]
mod ely_rock_rim;
#[path = "mesh/elevated_piers.rs"]
mod elevated_piers;
pub(crate) fn pier_over_water(
    map: &str,
    source: &VisualTileSource,
    north: Option<&VisualTileSource>,
) -> bool {
    elevated_piers::water_under_deck(map, source, north)
}
mod beach_banks;
#[path = "mesh/enclosed_ponds.rs"]
mod enclosed_ponds;
mod expedition;
#[path = "mesh/hall_of_fame_mn.rs"]
mod hall_of_fame_mn;
#[path = "mesh/johto_shore.rs"]
mod johto_shore;
#[path = "mesh/kanto_paving.rs"]
mod kanto_paving;
#[path = "mesh/kanto_shore.rs"]
mod kanto_shore;
mod mineral_paint;
mod minnesota_architecture;
mod shore_lights;
mod winter_landmarks;
mod shore_walk;
mod prairie_beds;
mod capitol_mall;
mod minnesota_banks;
mod minnesota_fair;
pub(crate) mod berry_tree;
pub(crate) mod field_props;
mod minnesota_gardens;
mod minnesota_route_art;
pub(crate) mod north_shore_life;
mod prairie_timber;
pub(crate) use prairie_timber::deck_position as timber_deck_position;
pub(crate) mod freshwater;
mod north_exposed_piers;
mod rapids_quay;
mod winona_boardwalk;
mod marais_boardwalk;
mod timber_walk;
mod public_courts;
mod winona_plaza;
mod winona_retaining;
mod winona_riverbank_firs;
mod leech_erratic;
mod fallen_cedar;
mod mill_waterfront;
mod duluth_berth;
mod public_piers;
mod valley_bridge;
mod valley_joinery;
pub(crate) mod headwaters_crossings;
mod stcloud_causeway;
mod shiner_bridge;
mod shiner_fishing_dock;
pub(crate) mod shiner_blooms;
mod shiner_trail_objects;
mod shiner_shore;
mod mixed_forest;
mod tall_tale_rock;
mod tall_tale_clearings;
mod minnesota_places;
mod minnesota_skyline;
mod minnesota_streets;
mod rochester_seam_floor;
mod rochester_forest_backing;
mod mothlight;
mod northstar_walls;
mod mountain_flanks;
mod outdoor_water;
#[path = "mesh/pebbles.rs"]
mod pebbles;
mod rocky_shore_cap;
#[path = "mesh/shore_ecology.rs"]
mod shore_ecology;

#[path = "mesh/background.rs"]
mod background;
mod basin_fixtures;
#[path = "mesh/cable_club.rs"]
mod cable_club;
mod cave_crowns;
mod cave_enclosure;
mod cave_formations;
pub(super) mod cave_landmarks;
mod cave_relics;
mod cave_reliefs;
mod den_platform;
mod den_water_boundary;
mod den_whirlpool;
#[path = "mesh/department_store.rs"]
mod department_store;
mod dragons_den;
#[path = "mesh/facility_radio.rs"]
mod facility_radio;
#[path = "mesh/facility_tables.rs"]
mod facility_tables;
#[path = "mesh/gate_counters.rs"]
mod gate_counters;
pub(super) mod glacier;
mod ground_samples;
mod mine_fixtures;
#[path = "mesh/modeled_dungeons.rs"]
mod modeled_dungeons;
#[path = "mesh/native_ground_bindings.rs"]
mod native_ground_bindings;
mod northstar_terrain;
#[path = "mesh/olivine_stage.rs"]
mod olivine_stage;
#[path = "mesh/outdoor_signs.rs"]
mod outdoor_signs;
#[path = "mesh/park_flowerbed.rs"]
mod park_flowerbed;
#[path = "mesh/park_fountain_basin.rs"]
mod park_fountain_basin;
mod park_basin;
mod ely_kettle_pond;
#[path = "mesh/park_scenery.rs"]
mod park_scenery;
#[path = "mesh/park_side_fence.rs"]
mod park_side_fence;
#[path = "mesh/rocket_plants.rs"]
mod rocket_plants;
#[path = "mesh/rooftop_sky.rs"]
mod rooftop_sky;
#[path = "mesh/ship_fronts.rs"]
mod ship_fronts;
#[path = "mesh/ship_rooms.rs"]
mod ship_rooms;
#[path = "mesh/sprout_pillar.rs"]
mod sprout_pillar;
#[path = "mesh/traditional_room.rs"]
mod traditional_room;

pub(crate) fn movable_cave_stone(frozen: bool, dark: bool, variant: u8) -> SurfaceMeshData {
    modeled_dungeons::movable_stone(frozen, dark, variant)
}
#[path = "mesh/cave_cliff.rs"]
mod cave_cliff;
#[path = "mesh/cave_shore.rs"]
mod cave_shore;
#[path = "mesh/city_gardens.rs"]
mod city_gardens;
#[path = "mesh/city_railway.rs"]
mod city_railway;
pub(crate) use city_railway::{has_track, rail_origin};
#[path = "mesh/route20_islands.rs"]
mod route20_islands;
#[path = "mesh/glacier_clearing.rs"]
mod glacier_clearing;
#[path = "mesh/gym_scenery.rs"]
mod gym_scenery;
#[path = "mesh/hall_machine.rs"]
mod hall_machine;
#[path = "mesh/ice_ground.rs"]
mod ice_ground;
mod rime;
#[path = "mesh/ice_shacks.rs"]
mod ice_shacks;
#[path = "mesh/ice_shelf.rs"]
mod ice_shelf;
#[path = "mesh/kanto_cave_palette.rs"]
mod kanto_cave_palette;
#[path = "mesh/lance_terraces.rs"]
mod lance_terraces;
mod league_banks;
mod league_liquids;
#[path = "mesh/league_terraces.rs"]
mod league_terraces;
#[path = "mesh/ledge_approach.rs"]
mod ledge_approach;
mod mineral_coords;
mod post_finish;
mod housewares;
pub(crate) use housewares::shorecast;
#[path = "mesh/modeled_exteriors.rs"]
mod modeled_exteriors;
#[path = "mesh/modeled_interiors.rs"]
mod modeled_interiors;
pub(crate) mod winona_field_station;
#[path = "mesh/mountain_portals.rs"]
mod mountain_portals;
#[path = "mesh/native_home_timber.rs"]
mod native_home_timber;
#[path = "mesh/new_bark.rs"]
mod new_bark;
mod mankato_native_canopies;
mod metro_south_canopies;
mod shore_native_canopies;
mod boreal_native_canopies;
mod moorhead_native_canopies;
#[path = "mesh/moorhead_civic_turf.rs"]
mod moorhead_civic_turf;
mod mankato_civic_turf;
mod mankato_gym_forecourt;
mod route19_native_headbutt;
mod boundary_native_canopies;
mod lake_native_canopies;
mod falls_native_canopies;
mod winona_native_canopies;
pub(crate) use new_bark::{TrackSurface, track_surface};
#[path = "mesh/outdoor_mountains.rs"]
mod outdoor_mountains;
mod wooded_terraces;
mod pokecom_console;
mod pokecom_display;
#[path = "mesh/radio_glazing.rs"]
mod radio_glazing;
#[path = "mesh/rigid_buildings.rs"]
mod rigid_buildings;
#[path = "mesh/seafoam_palette.rs"]
mod seafoam_palette;
#[path = "mesh/soul_offerings.rs"]
mod soul_offerings;
#[path = "mesh/source_forest_floor.rs"]
mod source_forest_floor;
#[path = "mesh/terraces.rs"]
mod terraces;
pub(crate) use terraces::RailHeights;
#[path = "mesh/train_station_scenery.rs"]
mod train_station_scenery;
mod station_hall;
#[path = "mesh/violet_gym_pits.rs"]
mod violet_gym_pits;
pub(crate) fn native_healing_owner_allows(
    frame: &VisualWorldFrame,
    profiles: &crate::live_profiles::Document,
    column: usize,
    row: usize,
) -> bool {
    let cells = frame.tiles.iter().collect::<Vec<_>>();
    let g = GridGeometry {
        width: frame.grid_size.x as usize,
        height: frame.grid_size.y as usize,
        tile_width: frame.tile_size.x,
        tile_height: frame.tile_size.y,
        origin_x: 0.,
        origin_z: 0.,
    };
    modeled_interiors::native_healing_owner_allows(&frame.map_id, &cells, &g, profiles, column, row)
}
pub(crate) fn native_clinic_map(map: &str) -> bool {
    modeled_interiors::kanto_native_floor_map(map) && crate::pokecenter::is_lobby(map)
}
pub(crate) fn traditional_tabletop_height(
    frame: &VisualWorldFrame,
    profiles: Option<&crate::live_profiles::Document>,
    point: bevy::prelude::Vec2,
) -> Option<f32> {
    let cell = crate::tile_at_visual_point(frame, point)?;
    let cells = frame.tiles.iter().collect::<Vec<_>>();
    let g = GridGeometry {
        width: frame.grid_size.x as usize,
        height: frame.grid_size.y as usize,
        tile_width: frame.tile_size.x,
        tile_height: frame.tile_size.y,
        origin_x: 0.,
        origin_z: 0.,
    };
    modeled_interiors::traditional_tabletop_height(
        &frame.map_id,
        &cells,
        &g,
        profiles,
        cell.x as usize,
        cell.y as usize,
    )
}
pub(crate) fn radio_stair_support_correction(
    frame: &VisualWorldFrame,
    cell: bevy::prelude::UVec2,
    foot: bevy::prelude::Vec2,
    resolved: &[f32],
) -> f32 {
    modeled_interiors::radio_stair_support_correction(frame, cell, foot, resolved)
}
pub(crate) fn hall_healing_effects_supported(
    frame: &VisualWorldFrame,
    profiles: Option<&crate::live_profiles::Document>,
) -> bool {
    hall_machine::effects_supported(frame, profiles)
}
pub(crate) fn hall_stair_support_correction(
    frame: &VisualWorldFrame,
    cell: bevy::prelude::UVec2,
    foot: bevy::prelude::Vec2,
    resolved: &[f32],
) -> f32 {
    hall_machine::support_correction(frame, cell, foot, resolved)
}
pub(crate) fn league_stair_support_correction(
    frame: &VisualWorldFrame,
    cell: bevy::prelude::UVec2,
    foot: bevy::prelude::Vec2,
    resolved: &[f32],
) -> f32 {
    league_terraces::support_correction(frame, cell, foot, resolved)
}
#[path = "mesh/terrace_datum.rs"]
mod terrace_datum;
#[path = "mesh/terrace_levels.rs"]
mod terrace_levels;
pub use terrace_datum::source_terrace_datum;
#[path = "mesh/terrace_regions.rs"]
mod terrace_regions;
pub(crate) use terrace_regions::north_shore::{CURRENT_VECTORS, river_currents, spray_landing};
pub use terrace_regions::{TerraceSourceRegion, connected_source_terrace_datum};
/// Saffron and the Seafoam coast are level ground; Tin Tower hops cross
/// barriers on one floor. The three source-authored Minnesota indoor
/// industrial courses have raised fixture/sky/ice geometry on an explicit
/// shared floor plane, not stacked outdoor terraces. Their native jump
/// edges still control movement and hop animation; do not grade the floor
/// cumulatively across a series of indoor puzzle barriers.
pub fn jump_changes_floor_level(map: &str) -> bool {
    !matches!(map, "SaffronCity" | "Route20" | "MnMinneapolisGym" | "MnStCloudGym" | "MnDuluthGym")
        && !modeled_dungeons::tin_tower_guardian_map(map)
}
pub(crate) fn terrace_support_correction(
    frame: &VisualWorldFrame,
    cell: bevy::prelude::UVec2,
    foot: bevy::prelude::Vec2,
) -> f32 {
    terraces::support_correction(frame, cell, foot)
}
pub(crate) fn mountain_support_correction(
    frame: &VisualWorldFrame,
    cell: bevy::prelude::UVec2,
    foot: bevy::prelude::Vec2,
    resolved_heights: &[f32],
) -> f32 {
    outdoor_mountains::support_correction(frame, cell, foot, resolved_heights)
}
pub(crate) fn mountain_walking_surface(
    frame: &VisualWorldFrame,
    cell: bevy::prelude::UVec2,
) -> bool {
    outdoor_mountains::walking_surface(frame, cell)
}
/// The same native standing-water lift used by the completed terrain mesh.
/// A positive lake datum is water, while additional deck support is land.
pub(crate) fn native_water_support_offset(
    frame: &VisualWorldFrame,
    cell: bevy::prelude::UVec2,
) -> f32 {
    let g = GridGeometry {
        width: frame.grid_size.x as usize,
        height: frame.grid_size.y as usize,
        tile_width: frame.tile_size.x,
        tile_height: frame.tile_size.y,
        origin_x: 0.,
        origin_z: 0.,
    };
    if cell.x >= frame.grid_size.x
        || cell.y >= frame.grid_size.y
        || frame.tiles.len() != g.width * g.height
    {
        return 0.;
    }
    let cells = frame.tiles.iter().collect::<Vec<_>>();
    let field = terraces::Field::with_source(
        &frame.jump_ledges,
        &g,
        [frame.grid_origin.x, frame.grid_origin.y],
        &cells,
    )
    .with_datum(frame.terrace_datum.as_deref()).with_map(&frame.map_id).with_source_regions(&frame.source_regions);
    field.water_offset(cell.y as usize * g.width + cell.x as usize, &cells)
}
#[path = "mesh/ordinary_house.rs"]
mod ordinary_house;
#[path = "mesh/outdoor_entry_mat.rs"]
mod outdoor_entry_mat;
#[path = "mesh/outdoor_stairs.rs"]
mod outdoor_stairs;
pub(crate) mod ridge_steps;
#[path = "mesh/outdoor_stone.rs"]
mod outdoor_stone;
mod cliff_finish;
mod strata;
#[path = "mesh/players_house.rs"]
mod players_house;
#[path = "mesh/rock_bases.rs"]
mod rock_bases;
#[path = "mesh/slowpoke_well.rs"]
mod slowpoke_well;
#[path = "mesh/traditional_house.rs"]
mod traditional_house;

use std::cell::LazyCell;
use std::collections::{HashMap, VecDeque};

use bevy::{
    asset::AssetId,
    asset::RenderAssetUsages,
    mesh::Indices,
    prelude::{Assets, Handle, Image, Mesh, Vec2, Vec3},
    render::render_resource::PrimitiveTopology,
};
use crystal_render_api::{VisualTile, VisualTileSource, VisualWorldFrame};

use self::ground_samples::GroundSamples;
use crate::battle_tower::tree_group as battle_tower_tree_group;
use crate::building_catalog::BUILDING_TEMPLATES;
use crate::building_style::{
    HOUSE_WALL_INSET_PIXELS, burned_tower_roof_style, is_celadon_department_store,
    lighthouse_depth_pixels, tin_tower_storeys, tin_tower_upper_source_x, uses_center_ridge_roof,
    uses_kanto_museum_ridge,
};
use crate::elevation::resolve_authored_mountain_tiers;
use crate::park::{FountainPlacement, fountain_placements};
use crate::profile::{
    CellShape, KANTO_GROUND_TILE_INDEX, LedgeFace, SOURCE_TILE_HEIGHT, SolidKind, shape_for_source,
    shape_for_source_on_map, support_height,
};
use crate::rock_platform::resolve_rock_platform_tiers;
use crate::waterfall::{WaterfallPlacement, waterfall_placements};

const TEXTURED_SHADE: [f32; 4] = [1.0, 1.0, 1.0, 1.0];

/// How one source cell is consumed by the optional renderer. This is exposed
/// for the full-game coverage auditor; gameplay never reads it.
#[derive(Clone, Copy, Debug, Eq, Ord, PartialEq, PartialOrd)]
pub enum CellCoverageKind {
    Flat,
    Building,
    Tree,
    Water,
    Plane,
    Waterfall,
    Cutout,
    Relief,
    Shore,
    Raised,
    Ramp,
    Facade,
    Ledge,
}

impl CellCoverageKind {
    pub const fn label(self) -> &'static str {
        match self {
            Self::Flat => "flat",
            Self::Building => "building",
            Self::Tree => "tree",
            Self::Water => "water",
            Self::Plane => "plane",
            Self::Waterfall => "waterfall",
            Self::Cutout => "cutout",
            Self::Relief => "relief",
            Self::Shore => "shore",
            Self::Raised => "raised",
            Self::Ramp => "ramp",
            Self::Facade => "facade",
            Self::Ledge => "ledge",
        }
    }
}
// The reference volume renderer slightly darkens flat structure tops so the
// folded native cliff courses read as vertical faces instead of one continuous
// sheet of equally lit pixels.
const BANK_TOP_SHADE: [f32; 4] = [0.85, 0.85, 0.85, 1.0];
const SOURCE_TILE_PIXELS: usize = SOURCE_TILE_HEIGHT as usize;
const TRADITIONAL_ROOF_FASCIA_PIXELS: usize = 2;

#[derive(Clone, Debug, Default)]
pub struct TerrainImageSamples {
    pixels: HashMap<AssetId<Image>, TileImageSample>,
}

#[derive(Clone, Debug)]
enum TileImageSample {
    Rgba(Vec<u8>),
    Invalid,
}

impl TerrainImageSamples {
    pub fn capture(frame: &VisualWorldFrame, images: &Assets<Image>) -> Self {
        let mut samples = Self::default();
        let mut previous = None;
        for texture in frame.tiles.iter().flat_map(|tile| {
            let active = std::iter::once(&tile.texture);
            // The compiled geometry key uses frame zero of each strip.
            // Always retain the current frame for live terrain generation.
            #[cfg(all(not(target_arch = "wasm32"), feature = "terrain-worker"))]
            let active = active.chain(tile.animation_frames.as_ref()
                .and_then(|family| family.first()).filter(|image| image.id() != tile.texture.id()));
            active
        }) {
            let id = texture.id();
            if previous == Some(id) {
                continue;
            }
            previous = Some(id);
            samples.pixels.entry(id).or_insert_with(|| {
                let Some(image) = images.get(texture) else {
                    return TileImageSample::Invalid;
                };
                let Some(pixels) = &image.data else {
                    return TileImageSample::Invalid;
                };
                let size = image.texture_descriptor.size;
                let expected_len = SOURCE_TILE_PIXELS * SOURCE_TILE_PIXELS * 4;
                if size.width as usize != SOURCE_TILE_PIXELS
                    || size.height as usize != SOURCE_TILE_PIXELS
                    || size.depth_or_array_layers != 1
                    || pixels.len() != expected_len
                {
                    TileImageSample::Invalid
                } else {
                    TileImageSample::Rgba(pixels.clone())
                }
            });
        }
        samples
    }
}

#[derive(Clone, Debug, Default, PartialEq)]
pub struct SurfaceMeshData {
    pub positions: Vec<[f32; 3]>,
    pub normals: Vec<[f32; 3]>,
    pub uvs: Vec<[f32; 2]>,
    pub colors: Vec<[f32; 4]>,
    pub indices: Vec<u32>,
    /// Authored source ranges allowed to fade when they obstruct the player.
    /// Runtime groups retain this ownership before static spatial batching.
    /// This metadata never changes positions or footing. UV1 remains available
    /// as a compatibility/audit mask; the current fade shader does not read it.
    /// UV0 remains the native texture coordinate; unmarked meshes omit UV1.
    pub cutaway_ranges: Vec<std::ops::Range<usize>>,
}

impl SurfaceMeshData {
    /// Release substantial builder growth slack before partitioning duplicates
    /// referenced attributes. Compact one buffer at a time to bound overlap.
    pub(super) fn compact_build_storage(&mut self) {
        fn compact<T>(values: &mut Vec<T>) {
            let spare = values.capacity() - values.len();
            if spare > values.len() / 4
                && spare.saturating_mul(std::mem::size_of::<T>()) >= 1024 * 1024
            {
                values.shrink_to_fit();
            }
        }
        compact(&mut self.positions);
        compact(&mut self.normals);
        compact(&mut self.uvs);
        compact(&mut self.colors);
        compact(&mut self.indices);
    }

    /// Static draw batches can use narrower indices without changing a single
    /// vertex or triangle. Animated/rigged consumers retain their u32 contract.
    pub(super) fn into_compact_mesh(mut self) -> Mesh {
        let source = std::mem::take(&mut self.indices);
        let indices = if source.iter().all(|&i| i <= u16::MAX as u32) {
            Indices::U16(source.into_iter().map(|i| i as u16).collect())
        } else {
            Indices::U32(source)
        };
        // Ownership has already become whole-object fade groups. Their shader
        // reads a group uniform, never the old UV1 eligibility mask. Keep that
        // mask available to ordinary into_mesh audit/rig consumers, but avoid
        // allocating and uploading eight unused bytes per static vertex.
        self.cutaway_ranges.clear();
        let mut mesh = self.into_mesh();
        mesh.insert_indices(indices);
        #[cfg(target_arch = "wasm32")]
        crate::browser_memory::align_indices(&mut mesh);
        crate::compact_vertices::remove_constant_color_alpha(&mut mesh);
        mesh
    }

    pub fn into_mesh(self) -> Mesh {
        let mut mesh = Mesh::new(
            PrimitiveTopology::TriangleList,
            // Terrain revisions are complete replacements. Move geometry to
            // the renderer instead of cloning and retaining its CPU buffers.
            RenderAssetUsages::RENDER_WORLD,
        );
        if !self.cutaway_ranges.is_empty()
            && crate::interior_cutaway::diagnostic_mode()
                != crate::interior_cutaway::DiagnosticMode::OmitUv1
        {
            let mut mask = vec![[0.0_f32, 0.0]; self.positions.len()];
            for range in self.cutaway_ranges {
                mask[range].fill([1.0, 0.0]);
            }
            mesh.insert_attribute(Mesh::ATTRIBUTE_UV_1, mask);
        }
        mesh.insert_attribute(Mesh::ATTRIBUTE_POSITION, self.positions);
        mesh.insert_attribute(Mesh::ATTRIBUTE_NORMAL, self.normals);
        mesh.insert_attribute(Mesh::ATTRIBUTE_UV_0, self.uvs);
        mesh.insert_attribute(Mesh::ATTRIBUTE_COLOR, self.colors);
        mesh.insert_indices(Indices::U32(self.indices));
        mesh
    }

    pub fn quad_count(&self) -> usize {
        self.indices.len() / 6
    }
}

/// Two material domains are intentional. `textured` contains only native
/// top-facing cells and one-tile-high authored facade bands. `solid` contains
/// generated thickness, so source artwork can never be stretched down a wall.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct TerrainMeshData {
    // Build-local climate, never uploaded or used for footing.
    canopy_stage: crystal_render_api::CanopyStage,
    snow_ground: Option<bool>,
    /// The small fixture list survives the bake so moving models can receive
    /// the light. The room's illumination grid and blockers stay build-local.
    pub(crate) room_lights: Vec<crate::city_lights::Emitter>,
    /// Stove outlets paired with the exact door support of the parent roof.
    pub(crate) flues: Vec<(Vec3, Vec2)>,
    /// Interior perimeter sections disappear when viewed from outside their
    /// inward-facing plane. The plane is (normal X, normal Z, signed offset).
    pub(crate) camera_wall_solid_ranges: Vec<(std::ops::Range<usize>, [f32; 3])>,
    pub(crate) camera_wall_textured_ranges: Vec<(std::ops::Range<usize>, [f32; 3])>,
    /// Exact authored building ranges share one visibility sample when they fade.
    pub(crate) coverage_fade_ranges: Vec<std::ops::Range<usize>>,
    /// Tall landmarks keep their silhouette above a local player aperture.
    pub(crate) landmark_reveal_ranges: Vec<std::ops::Range<usize>>,
    /// Source-authored cabinets use depth-writing coverage during reveal;
    /// their closed faces must not blend over one another during restoration.
    pub(crate) depth_coverage_textured_ranges: Vec<std::ops::Range<usize>>,
    /// Solid counter bays use the same depth-writing reveal as painted bays.
    pub(crate) depth_coverage_solid_ranges: Vec<std::ops::Range<usize>>,
    /// Closed layered objects use smooth depth-writing alpha and smaller 3D sort leaves.
    pub(crate) layered_alpha_textured_ranges: Vec<std::ops::Range<usize>>,
    /// Authored structures translate at their doorway support; terrain grades
    /// must not bend roof decks through independently tessellated tiles.
    pub(crate) rigid_buildings: Vec<rigid_buildings::Building>,
    /// Painted roof and front ranges sharing the shell's doorway datum.
    pub(crate) rigid_paint: Vec<rigid_buildings::Building>,
    pub(crate) scenery: Vec<crate::scenery_surfaces::ScenerySurface>,
    pub(crate) hatchery_swimmers: Vec<crate::hatchery_swimmers::Specimen>,
    pub(crate) background: Option<RepeatingBackground>,
    pub(crate) tree_instances: Vec<TreeMeshInstance>,
    tree_cache: Option<HashMap<TreeMeshKey, usize>>,
    /// Temporary source-plot occupancy, shared by all trees in one build.
    tree_neighborhood: Option<Vec<bool>>,
    /// Complete source drawings, keyed by the connected plot's map. Only
    /// used while assembling the grove recipes for this terrain build.
    understory_coverage: HashMap<String, Vec<bool>>,
    /// Temporary authored cap ownership, retained through mineral deformation.
    /// Cleared after hidden backing is built; never uploaded to the renderer.
    mineral_cap_ranges: Option<Vec<std::ops::Range<usize>>>,
    /// Complete cave mouths share one monotone mountain deformation.
    /// Consumed before terrace fitting; never retained by the renderer.
    mountain_portals: Vec<mountain_portals::Portal>,
    pub textured: SurfaceMeshData,
    pub solid: SurfaceMeshData,
    /// Rock beyond authenticated cave map bounds; separate reveal policy.
    pub(crate) cave_enclosure: SurfaceMeshData,
    /// Authored ownership links between solid and textured fade ranges. Each
    /// pair stores a vertex anchor inside the owning range of those domains.
    /// A caption and its housing must share one camera-visibility state.
    pub(crate) cutaway_links: Vec<(usize, usize)>,
    /// Original buried-join ordinals retained for partition/coverage audits.
    /// Whole-object translucency keeps these faces in their owning wall group;
    /// ordinary `into_meshes` consumers also retain every original triangle.
    pub(crate) reveal_join_batches: Vec<Vec<usize>>,
    pub animated_textured: SurfaceMeshData,
    pub animated_solid: SurfaceMeshData,
    /// Only pillars actually selected by the completed build may animate.
    pub(crate) animated_pillars: Vec<[usize; 2]>,
    pub(crate) animated_train_doors: bool,
    pub footing_heights: Vec<f32>,
    /// Actual source cells consumed by successful original-model appends.
    /// This deliberately excludes old relief, cards and recolored ground.
    /// It is diagnostic render metadata and never influences gameplay.
    pub authored_cells: Vec<Option<&'static str>>,
}

#[derive(Clone, Debug, PartialEq)]
pub(crate) struct RepeatingBackground {
    pub mesh: SurfaceMeshData,
    pub texture: Handle<Image>,
    /// Preserve the selected ground identity even when several sources share art.
    pub source: VisualTileSource,
    /// Actual donor in this frame; connected maps can share identical art.
    pub source_cell: [usize; 2],
}

#[derive(Clone, Debug, Default, PartialEq)]
pub(crate) struct TreeMeshInstance {
    pub mesh: SurfaceMeshData,
    pub origins: Vec<[f32; 3]>,
}

#[derive(Clone, Debug, PartialEq, Eq, Hash)]
struct TreeMeshKey {
    rounded: bool,
    thickness: u32,
    width: usize,
    height: usize,
    scale: [u32; 2],
    mask: Vec<bool>,
    pixels: Vec<[u8; 4]>,
}

impl TerrainMeshData {
    /// Legacy partition used by the indexed-geometry regression tests.
    /// The current whole-object fade renderer keeps complete source groups.
    /// This helper preserves all triangles and attributes if a consumer splits
    /// the recorded joins for a coverage audit.
    pub(crate) fn take_reveal_join_batches(&mut self) -> Vec<SurfaceMeshData> {
        let ordinals = std::mem::take(&mut self.reveal_join_batches);
        if ordinals.is_empty() {
            return Vec::new();
        }
        let original = std::mem::take(&mut self.solid);
        let mut marked = vec![false; original.positions.len()];
        for range in &original.cutaway_ranges {
            marked[range.clone()].fill(true);
        }
        let mut remap = vec![u32::MAX; original.positions.len()];
        let mut retained = vec![true; original.indices.len() / 3];
        let mut batches = Vec::with_capacity(ordinals.len());
        for ordinals in ordinals {
            for &ordinal in &ordinals {
                retained[ordinal] = false;
            }
            let indices = ordinals.into_iter().flat_map(|ordinal| {
                original.indices[ordinal * 3..ordinal * 3 + 3]
                    .iter()
                    .copied()
            });
            batches.push(select_surface_indices(
                &original, &marked, &mut remap, indices,
            ));
        }
        let indices = original
            .indices
            .chunks_exact(3)
            .zip(retained)
            .filter(|(_, keep)| *keep)
            .flat_map(|(triangle, _)| triangle.iter().copied());
        self.solid = select_surface_indices(&original, &marked, &mut remap, indices);
        batches
    }

    pub fn into_meshes(mut self) -> (Mesh, Mesh) {
        fn append(target: &mut SurfaceMeshData, mut source: SurfaceMeshData) {
            let base = target.positions.len() as u32;
            target.cutaway_ranges.extend(
                source
                    .cutaway_ranges
                    .into_iter()
                    .map(|range| range.start + base as usize..range.end + base as usize),
            );
            target.positions.append(&mut source.positions);
            target.normals.append(&mut source.normals);
            target.uvs.append(&mut source.uvs);
            target.colors.append(&mut source.colors);
            target
                .indices
                .extend(source.indices.into_iter().map(|index| index + base));
        }
        append(&mut self.textured, self.animated_textured);
        append(&mut self.solid, self.animated_solid);
        for swimmer in self.hatchery_swimmers {
            crate::hatchery_swimmers::append_resting(&mut self.solid, swimmer);
        }
        (self.textured.into_mesh(), self.solid.into_mesh())
    }
}

pub(crate) fn select_surface_indices(
    source: &SurfaceMeshData,
    marked: &[bool],
    remap: &mut [u32],
    indices: impl Iterator<Item = u32>,
) -> SurfaceMeshData {
    let mut selected = SurfaceMeshData::default();
    let mut touched = Vec::new();
    for index in indices {
        let old = index as usize;
        if remap[old] == u32::MAX {
            let next = selected.positions.len();
            remap[old] = next as u32;
            touched.push(old);
            selected.positions.push(source.positions[old]);
            selected.normals.push(source.normals[old]);
            selected.uvs.push(source.uvs[old]);
            selected.colors.push(source.colors[old]);
            if marked[old] {
                if let Some(range) = selected.cutaway_ranges.last_mut()
                    && range.end == next
                {
                    range.end += 1;
                } else {
                    selected.cutaway_ranges.push(next..next + 1);
                }
            }
        }
        selected.indices.push(remap[old]);
    }
    for old in touched {
        remap[old] = u32::MAX;
    }
    selected
}

/// Builds a combined textured surface mesh and a separate untextured solid
/// mesh from explicitly addressed cells and clean-room source profiles.
pub fn build_terrain_mesh(frame: &VisualWorldFrame) -> Result<TerrainMeshData, TerrainMeshError> {
    build_terrain_mesh_internal(frame, None, false, None, None, None)
}

/// Runtime variant that removes the authored ground pixels from upright tree
/// and prop bands. Buildings remain complete opaque source bands.
pub fn build_terrain_mesh_with_images(
    frame: &VisualWorldFrame,
    images: &Assets<Image>,
) -> Result<TerrainMeshData, TerrainMeshError> {
    let samples = TerrainImageSamples::capture(frame, images);
    build_terrain_mesh_with_samples(frame, &samples)
}

/// Headless verification of the same bundled profile + authored-model path
/// used by the game. Asset samples stay in memory and no GPU is required.
pub fn audit_terrain_mesh_with_images(
    frame: &VisualWorldFrame,
    images: &Assets<Image>,
) -> Result<TerrainMeshData, TerrainMeshError> {
    let samples = TerrainImageSamples::capture(frame, images);
    let profiles = crate::live_profiles::LiveProfiles::default();
    build_terrain_mesh_internal(
        frame,
        Some(&samples),
        true,
        Some(&profiles.document),
        None,
        None,
    )
}

fn mark_authored_rect(
    mesh: &mut TerrainMeshData,
    geometry: &GridGeometry,
    rect: [usize; 4],
    label: &'static str,
) {
    // Focused geometry tests use a default mesh without diagnostic buffers.
    if mesh.authored_cells.len() != geometry.width * geometry.height {
        return;
    }
    let [column, row, width, height] = rect;
    for y in row..row + height {
        for x in column..column + width {
            let entry = &mut mesh.authored_cells[y * geometry.width + x];
            debug_assert!(
                entry.is_none() || *entry == Some(label),
                "two authored models consumed the same source cell"
            );
            *entry = Some(label);
        }
    }
}

pub fn build_terrain_mesh_with_samples(
    frame: &VisualWorldFrame,
    samples: &TerrainImageSamples,
) -> Result<TerrainMeshData, TerrainMeshError> {
    build_terrain_mesh_internal(frame, Some(samples), false, None, None, None)
}

#[cfg(test)]
fn build_instanced_terrain_mesh_with_samples(
    frame: &VisualWorldFrame,
    samples: &TerrainImageSamples,
) -> Result<TerrainMeshData, TerrainMeshError> {
    build_terrain_mesh_internal(frame, Some(samples), true, None, None, None)
}

/// Runtime meshes share identical painted hulls instead of expanding every copy.
pub(crate) fn build_instanced_terrain_mesh_with_profiles(
    frame: &VisualWorldFrame,
    samples: &TerrainImageSamples,
    profiles: &crate::live_profiles::Document,
) -> Result<TerrainMeshData, TerrainMeshError> {
    build_terrain_mesh_internal(frame, Some(samples), true, Some(profiles), None, None)
}

pub(crate) struct RuntimeTerrainBuild {
    pub terrain: TerrainMeshData,
    pub grove_groups: Vec<crate::occluder_fade::PreparedGroup>,
    pub grove_opaque: Vec<SurfaceMeshData>,
    pub streamed_groves: Option<std::sync::Arc<StreamedGroves>>,
}

/// Prepare completed grove objects individually. Each source buffer is released
/// before preparing the next object's render buffers, bounding source/render
/// overlap. Diagnostic mesh builders remain complete.
pub(crate) fn build_runtime_terrain_mesh_with_profiles(
    frame: &VisualWorldFrame,
    samples: &TerrainImageSamples,
    profiles: &crate::live_profiles::Document,
) -> Result<RuntimeTerrainBuild, TerrainMeshError> {
    let _trace = crate::loading_trace::span(
        "region.build_runtime",
        || serde_json::json!({"map": frame.map_id.as_ref()}),
    );
    let mut pending = begin_runtime_terrain_mesh_with_profiles(frame, samples, profiles)?;
    while !pending.advance(64) {}
    Ok(pending.finish())
}

/// Exact source context for groves whose expansion is deferred across updates.
#[derive(Clone)]
enum DeferredClaims {
    Static(Vec<Option<&'static str>>),
    #[cfg(feature = "terrain-worker")]
    Owned(Vec<Option<String>>),
}
impl Default for DeferredClaims {
    fn default() -> Self {
        Self::Static(Vec::new())
    }
}
impl DeferredClaims {
    fn static_copy(&self) -> Vec<Option<&'static str>> {
        match self {
            Self::Static(claims) => claims.clone(),
            #[cfg(feature = "terrain-worker")]
            Self::Owned(_) => Vec::new(),
        }
    }
    fn unclaimed(&self, index: usize) -> bool {
        match self {
            Self::Static(claims) => claims.get(index).is_none_or(Option::is_none),
            #[cfg(feature = "terrain-worker")]
            Self::Owned(claims) => claims.get(index).is_none_or(Option::is_none),
        }
    }
}
#[derive(Default, Clone)]
struct DeferredGroves {
    terrace_datum: Option<std::sync::Arc<crystal_render_api::VisualTerraceDatum>>,
    bank_regions: std::sync::OnceLock<Vec<[f32; 4]>>,
    recipes: std::collections::VecDeque<new_bark::GroveRecipe>,
    geometry: Option<GridGeometry>,
    origin: [i32; 2],
    jump_ledges: std::sync::Arc<[crystal_render_api::VisualJumpLedge]>,
    cells: Vec<VisualTile>,
    shapes: Vec<CellShape>,
    claims: DeferredClaims,
}
impl DeferredGroves {
    fn uses_terrace(&self) -> bool {
        !self.jump_ledges.is_empty()
            || self
                .terrace_datum
                .as_ref()
                .is_some_and(|d| d.levels.iter().flatten().any(|&height| height != 0.))
    }
    fn next(&mut self) -> Option<Vec<crate::occluder_fade::PreparedGroup>> {
        let recipe = self.recipes.pop_front()?;
        Some(self.prepare_recipe(recipe, None))
    }
    fn prepare_recipe(
        &self,
        recipe: new_bark::GroveRecipe,
        library: Option<&crate::forest_instances::Library>,
    ) -> Vec<crate::occluder_fade::PreparedGroup> {
        let _trace = crate::loading_trace::span(
            "tree.prepare_exact_instance",
            || serde_json::json!({"coordinates":recipe.coordinates_for_trace()}),
        );
        let g = self.geometry.as_ref().expect("deferred source geometry");
        if !self.uses_terrace() {
            let regions = self
                .bank_regions
                .get_or_init(|| ledge_approach::grove_bank_regions(&self.cells, g));
            if !ledge_approach::grove_may_touch_bank(recipe.conservative_bounds(), regions) {
                return if let Some(library) = library {
                    recipe.prepare_instanced(library)
                } else {
                    recipe.prepare_shared()
                };
            }
            let coverage = recipe.coverage_fade;
            let mut object = TerrainMeshData {
                authored_cells: self.claims.static_copy(),
                ..Default::default()
            };
            recipe.append(&mut object);
            let cells = self.cells.iter().collect::<Vec<_>>();
            ledge_approach::finish_detached_grove_with_claims(
                &mut object,
                &cells,
                g,
                &self.shapes,
                self.origin,
                Some(&self.claims),
            );
            let mut groups = crate::shared_groves::prepare_surface(object.solid);
            crate::occluder_fade::set_coverage_fade(&mut groups, coverage);
            groups
        } else {
            let recipe = recipe.on_terrace(
                &self.jump_ledges,
                g,
                self.origin,
                self.terrace_datum.as_deref(),
            );
            if let Some(library) = library {
                recipe.prepare_instanced(library)
            } else {
                recipe.prepare_shared()
            }
        }
    }
}

pub(crate) struct PendingRuntimeTerrain {
    result: RuntimeTerrainBuild,
    groves: DeferredGroves,
}
pub(crate) struct StreamedGroves {
    source: DeferredGroves,
    bounds: Vec<(Vec3, Vec3)>,
}
impl StreamedGroves {
    fn new(source: DeferredGroves) -> Self {
        // Resolve authored terrace support alongside terrain preparation, not
        // while publishing the completed worker result on the render thread.
        let bounds = source
            .recipes
            .iter()
            .map(|recipe| {
                recipe
                    .clone()
                    .on_terrace(
                        &source.jump_ledges,
                        source.geometry.as_ref().unwrap(),
                        source.origin,
                        source.terrace_datum.as_deref(),
                    )
                    .conservative_bounds()
            })
            .collect();
        Self { source, bounds }
    }
    pub(crate) fn bounds(&self, index: usize) -> (Vec3, Vec3) {
        self.bounds[index]
    }
    pub(crate) fn len(&self) -> usize {
        self.source.recipes.len()
    }

    /// Base and height of each live hardwood, with the same terrace
    /// correction and trunk offset as the instanced crown.
    pub(crate) fn leaf_sites(
        &self,
    ) -> impl Iterator<Item = (Vec3, f32, crate::foliage::calendar::Leaf, [i32; 2])> + '_ {
        self.source.recipes.iter().zip(&self.bounds).filter_map(|(plot, (low, _))| {
            let crate::foliage::GroveFamily::Minnesota { tree, .. } = plot.family else {
                return None;
            };
            let leaf = tree.leaf()?;
            let [w, e, n, s] = plot.bounds;
            let offset = crate::foliage::grove_trunk_offset(plot.coordinates, (e - w).min(s - n));
            let base = Vec3::new(
                (w + e) * 0.5 + offset.x,
                low.y + plot.tile_height,
                (n + s) * 0.5 + offset.y,
            );
            Some((base, tree.height(plot.coordinates) * plot.tile_height, leaf, plot.coordinates))
        })
    }
    pub(crate) fn prepare(
        &self,
        index: usize,
        library: &crate::forest_instances::Library,
    ) -> Vec<crate::occluder_fade::PreparedGroup> {
        self.source
            .prepare_recipe(self.source.recipes[index].clone(), Some(library))
    }
    /// Only ordinary, completed shared prototypes are safe to publish inline.
    /// Bank-conforming objects retain the existing background exact-build path.
    #[cfg(not(target_arch = "wasm32"))]
    pub(crate) fn prepare_if_cached(
        &self,
        index: usize,
        library: &crate::forest_instances::Library,
    ) -> Option<Vec<crate::occluder_fade::PreparedGroup>> {
        let mut recipe = self.source.recipes[index].clone();
        let geometry = self.source.geometry.as_ref()?;
        if !self.source.uses_terrace() {
            // Do not initialize regional bank metadata on the frame thread.
            let regions = self.source.bank_regions.get()?;
            if ledge_approach::grove_may_touch_bank(recipe.conservative_bounds(), regions) {
                return None;
            }
        } else {
            recipe = recipe.on_terrace(
                &self.source.jump_ledges,
                geometry,
                self.source.origin,
                self.source.terrace_datum.as_deref(),
            );
        }
        let mut groups = library.prepare_if_cached_with_ground(
            recipe.bounds,
            recipe.base_height,
            recipe.tile_height,
            recipe.coordinates,
            recipe.neighbors,
            recipe.family,
            recipe.understory_bounds,
        )?;
        crate::occluder_fade::use_foliage_reveal(&mut groups, recipe.coverage_fade);
        Some(groups)
    }
}

#[cfg(all(test, not(target_arch = "wasm32")))]
mod cached_grove_tests {
    use super::*;
    use bevy::prelude::{IVec2, UVec2, Vec2};

    #[test]
    fn cached_groves_keep_the_full_preparations_reveal_policy() {
        use crate::foliage::GroveFamily;
        let library = crate::forest_instances::Library::default();
        for family in [
            GroveFamily::JohtoPine,
            GroveFamily::AncientForest,
            GroveFamily::KantoDeciduous,
            GroveFamily::ParkBroadleaf,
        ] {
            for coverage_fade in [false, true] {
                let recipe = new_bark::GroveRecipe {
                    family,
                    bounds: [-16., 16., -16., 16.],
                    base_height: 0.,
                    tile_height: 16.,
                    coordinates: [4, 8],
                    neighbors: [false; 4],
                    understory_bounds: None,
                    coverage_fade,
                };
                let expected = recipe.clone().prepare_instanced(&library);
                let source = DeferredGroves {
                    geometry: Some(GridGeometry {
                        width: 1,
                        height: 1,
                        tile_width: 16.,
                        tile_height: 16.,
                        origin_x: 0.,
                        origin_z: 0.,
                    }),
                    recipes: std::collections::VecDeque::from([recipe]),
                    ..Default::default()
                };
                source.bank_regions.set(Vec::new()).unwrap();
                let cached = StreamedGroves::new(source)
                    .prepare_if_cached(0, &library)
                    .unwrap();
                assert_eq!(
                    crate::occluder_fade::prepared_reveal_policies(&cached),
                    crate::occluder_fade::prepared_reveal_policies(&expected),
                    "cached {family:?} trees must retain the full preparation's reveal strength and coverage"
                );
                let signature = |groups| {
                    crate::occluder_fade::geometry_signature(&SurfaceMeshData::default(), groups)
                };
                assert_eq!(
                    signature(cached),
                    signature(expected),
                    "reveal policy cannot alter source geometry"
                );
            }
        }
    }

    #[test]
    fn deciduous_groves_use_the_same_kanto_shelf_as_the_rendered_ground() {
        let g = GridGeometry {
            width: 40,
            height: 72,
            tile_width: 8.,
            tile_height: 8.,
            origin_x: 0.,
            origin_z: 0.,
        };
        let edges = [
            (12, 4, 14),
            (12, 16, 24),
            (20, 4, 14),
            (28, 8, 16),
            (40, 4, 6),
            (40, 8, 14),
            (40, 16, 32),
            (48, 28, 32),
            (56, 4, 8),
            (56, 16, 32),
        ]
        .map(|(y, a, b)| crystal_render_api::VisualJumpLedge {
            start: IVec2::new(a, y),
            end: IVec2::new(b, y),
            descent: IVec2::Y,
        });
        let cell = tests::frame(
            1,
            1,
            vec![crystal_render_api::VisualTileSource {
                tileset_id: "kanto".into(),
                metatile_id: 1,
                subtile_column: 0,
                subtile_row: 0,
                tile_index: 0x2c,
            }],
        );
        let ground = terraces::Field::with_source(&edges, &g, [0, 0], &[&cell.tiles[0]]);
        let center = Vec2::new(7. * 8., 38.5 * 8.);
        let expected = ground.height(center);
        assert!(
            expected > terraces::Field::new(&edges, &g, [0, 0]).height(center) + 0.1,
            "the interrupted Kanto shelf must exercise its own elevation rules"
        );
        let recipe = new_bark::GroveRecipe {
            family: crate::foliage::GroveFamily::KantoDeciduous,
            bounds: [center.x - 8., center.x + 8., center.y - 8., center.y + 8.],
            base_height: 0.,
            tile_height: 8.,
            coordinates: [6, 37],
            neighbors: [false; 4],
            understory_bounds: None,
            coverage_fade: true,
        };
        let lifted = recipe.on_terrace(&edges, &g, [0, 0], None);
        assert!(
            (lifted.base_height - expected).abs() < 0.001,
            "streamed tree roots and plants must stand on the same ground shelf"
        );
    }

    #[test]
    fn positive_terrace_datum_lifts_cached_groves_without_local_jump_edges() {
        let library = crate::forest_instances::Library::default();
        let recipe = new_bark::GroveRecipe {
            family: crate::foliage::GroveFamily::KantoDeciduous,
            bounds: [0., 16., 0., 16.],
            base_height: 0.,
            tile_height: 16.,
            coordinates: [0, 0],
            neighbors: [false; 4],
            understory_bounds: None,
            coverage_fade: true,
        };
        let datum = crystal_render_api::VisualTerraceDatum {
            walkable_mineral: Default::default(),
            origin: IVec2::ZERO,
            size: UVec2::ONE,
            levels: vec![[2.; 4]].into(),
            open_water: None,
            water_barriers: Default::default(),
        };
        let source = DeferredGroves {
            geometry: Some(GridGeometry {
                width: 1,
                height: 1,
                tile_width: 16.,
                tile_height: 16.,
                origin_x: 0.,
                origin_z: 0.,
            }),
            terrace_datum: Some(std::sync::Arc::new(datum)),
            recipes: std::collections::VecDeque::from([recipe.clone()]),
            ..Default::default()
        };
        assert!(source.uses_terrace());
        let mut expected = recipe;
        expected.base_height = 24.;
        let expected_bounds = expected.conservative_bounds();
        let expected = expected.prepare_instanced(&library);
        let streamed = StreamedGroves::new(source);
        assert_eq!(
            streamed.bounds(0),
            expected_bounds,
            "prepared bounds must retain the authored positive terrace support"
        );
        let actual = streamed.prepare(0, &library);
        let cached = streamed.prepare_if_cached(0, &library).unwrap();
        let signature =
            |groups| crate::occluder_fade::geometry_signature(&SurfaceMeshData::default(), groups);
        assert_eq!(signature(expected.clone()), signature(actual));
        assert_eq!(signature(expected), signature(cached));
    }

    #[test]
    fn cached_publication_preserves_bank_conforming_background_ownership() {
        let library = crate::forest_instances::Library::default();
        let recipe = new_bark::GroveRecipe {
            family: crate::foliage::GroveFamily::JohtoPine,
            bounds: [-16., 16., -16., 16.],
            base_height: 0.,
            tile_height: 16.,
            coordinates: [4, 8],
            neighbors: [false; 4],
            understory_bounds: None,
            coverage_fade: true,
        };
        let _warm = recipe.clone().prepare_instanced(&library);
        let mut source = DeferredGroves {
            geometry: Some(GridGeometry {
                width: 1,
                height: 1,
                tile_width: 16.,
                tile_height: 16.,
                origin_x: 0.,
                origin_z: 0.,
            }),
            recipes: std::collections::VecDeque::from([recipe]),
            ..Default::default()
        };
        let uninitialized = StreamedGroves::new(source.clone());
        assert!(uninitialized.prepare_if_cached(0, &library).is_none());
        assert!(
            uninitialized.source.bank_regions.get().is_none(),
            "cached placement must never build regional metadata on the frame thread"
        );
        source.bank_regions.set(Vec::new()).unwrap();
        let ordinary = StreamedGroves::new(source.clone());
        assert!(ordinary.prepare_if_cached(0, &library).is_some());
        source.bank_regions = std::sync::OnceLock::new();
        source.bank_regions.set(vec![[-8., 8., -8., 8.]]).unwrap();
        let bank = StreamedGroves::new(source);
        assert!(
            bank.prepare_if_cached(0, &library).is_none(),
            "a completed canopy must not bypass unique bank-conforming geometry"
        );
    }
}

impl PendingRuntimeTerrain {
    pub(crate) fn into_streamed(mut self) -> RuntimeTerrainBuild {
        if !self.groves.recipes.is_empty() {
            self.result.streamed_groves =
                Some(std::sync::Arc::new(StreamedGroves::new(self.groves)));
        }
        self.result
    }
    /// Prepare at most this many complete source objects; no geometry is skipped.
    pub(crate) fn advance(&mut self, objects: usize) -> bool {
        self.advance_inner(objects, None)
    }
    pub(crate) fn advance_uploaded(&mut self, objects: usize, meshes: &mut Assets<Mesh>) -> bool {
        self.advance_inner(objects, Some(meshes))
    }
    fn advance_inner(&mut self, objects: usize, mut meshes: Option<&mut Assets<Mesh>>) -> bool {
        let started = bevy::platform::time::Instant::now();
        let interactive = meshes.is_some();
        let _trace = crate::loading_trace::span(
            "region.prepare_tree_instances",
            || serde_json::json!({"remaining": self.groves.recipes.len(), "budget": objects}),
        );
        for _ in 0..objects {
            let Some(mut groups) = self.groves.next() else {
                break;
            };
            if let Some(meshes) = meshes.as_deref_mut() {
                crate::occluder_fade::stage_group_meshes(&mut groups, meshes);
            }
            self.result.grove_groups.extend(groups);
            // Warm regions can place many shared trees in one frame. Stop at
            // the time budget after each whole object, rather than imposing an
            // eight-second one-tree-per-frame wait on a large source halo.
            if interactive && started.elapsed().as_secs_f64() >= 0.004 {
                break;
            }
        }
        self.groves.recipes.is_empty()
    }
    pub(crate) fn finish(self) -> RuntimeTerrainBuild {
        assert!(
            self.groves.recipes.is_empty(),
            "all full-detail groves must finish"
        );
        self.result
    }
}
pub(crate) fn begin_runtime_terrain_mesh_with_profiles(
    frame: &VisualWorldFrame,
    samples: &TerrainImageSamples,
    profiles: &crate::live_profiles::Document,
) -> Result<PendingRuntimeTerrain, TerrainMeshError> {
    begin_terrain_with_background(frame, samples, profiles, true)
}
/// Full native source geometry and shared grove recipes, with no synthetic
/// repeated apron that could cover a neighboring panorama map.
pub(crate) fn begin_distant_terrain_mesh_with_profiles(
    frame: &VisualWorldFrame,
    samples: &TerrainImageSamples,
    profiles: &crate::live_profiles::Document,
) -> Result<PendingRuntimeTerrain, TerrainMeshError> {
    begin_terrain_with_background(frame, samples, profiles, false)
}
fn begin_terrain_with_background(
    frame: &VisualWorldFrame,
    samples: &TerrainImageSamples,
    profiles: &crate::live_profiles::Document,
    background: bool,
) -> Result<PendingRuntimeTerrain, TerrainMeshError> {
    let mut groves = DeferredGroves::default();
    let mut terrain = build_terrain_mesh_internal_with_background(
        frame,
        Some(samples),
        true,
        Some(profiles),
        None,
        Some(&mut groves),
        background,
    )?;
    // This base remains live throughout progressive grove preparation. Free
    // builder growth slack now rather than carrying it into every later object.
    terrain.solid.compact_build_storage();
    terrain.textured.compact_build_storage();
    terrain.animated_solid.compact_build_storage();
    terrain.animated_textured.compact_build_storage();
    Ok(PendingRuntimeTerrain {
        result: RuntimeTerrainBuild {
            terrain,
            grove_groups: Vec::new(),
            grove_opaque: Vec::new(),
            streamed_groves: None,
        },
        groves,
    })
}

/// Rebuild animated flowers and selected pillars in the retained mesh's atlas slots.
/// Buildings, terrain and trees are neither traversed by their meshers nor uploaded.
pub(crate) fn build_animated_flowers(
    frame: &VisualWorldFrame,
    images: &Assets<Image>,
    pillars: &[[usize; 2]],
) -> Result<(Mesh, Mesh), TerrainMeshError> {
    build_animated_scene(frame, images, pillars, None)
}
pub(crate) fn station_train_door_openness(frame: &VisualWorldFrame) -> f32 {
    train_station_scenery::door_openness(frame)
}
pub(crate) fn build_animated_scene(
    frame: &VisualWorldFrame,
    images: &Assets<Image>,
    pillars: &[[usize; 2]],
    train_open: Option<f32>,
) -> Result<(Mesh, Mesh), TerrainMeshError> {
    let samples = TerrainImageSamples::capture(frame, images);
    let geometry = GridGeometry {
        width: frame.grid_size.x as usize,
        height: frame.grid_size.y as usize,
        tile_width: frame.tile_size.x,
        tile_height: frame.tile_size.y,
        origin_x: -(frame.grid_size.x as f32 * frame.tile_size.x) * 0.5,
        origin_z: -(frame.grid_size.y as f32 * frame.tile_size.y) * 0.5,
    };
    let mut textured = SurfaceMeshData::default();
    let mut solid_mesh = SurfaceMeshData::default();
    let cells = frame.tiles.iter().collect::<Vec<_>>();
    // A pillar or train-door update without flowers needs no ground lookup.
    let flower_ground = LazyCell::new(|| {
        let shapes = cells
            .iter()
            .map(|tile| shape_for_source_on_map(&frame.map_id, &tile.source))
            .collect::<Vec<_>>();
        let samples = GroundSamples::new(&cells, &shapes);
        (shapes, samples)
    });
    for tile in &frame.tiles {
        let Some(CellShape::Cutout {
            ground_tile_index, ..
        }) = crate::flower::flower_shape(&tile.source)
        else {
            continue;
        };
        let (shapes, grounds) = &*flower_ground;
        let ground = match grounds.flower(ground_tile_index,&tile.source) {
            Some(i)=>i,
            // A clipped private source may omit all twelve surrounding
            // same-bank donor glyphs. Static admission already leaves the
            // native flat image in that case: do not fabricate a bloom or
            // reject the retained animation frame.
            None if crate::flower::regional_flower_family(tile.source.tileset_id.as_ref()).is_some()=>continue,
            None=>return Err(TerrainMeshError::MissingGroundSample {
                column:tile.column,row:tile.row,tile_index:ground_tile_index,
            }),
        };
        let base_height = shapes[ground].surface_height(geometry.tile_height);
        let base_height = elevated_piers::garden_flower_base(&frame.map_id, &tile.source)
            .map_or(base_height, |h| {
                h * geometry.tile_height / SOURCE_TILE_HEIGHT
            });
        if minnesota_gardens::animated_flower(&mut solid_mesh, frame, tile, &geometry, base_height)
            || new_bark::append_flower(
                &mut solid_mesh,
                frame.map_id.as_ref(),
                tile,
                &geometry,
                base_height,
            )
            || modeled_exteriors::append_flower(
                &mut solid_mesh,
                frame.map_id.as_ref(),
                tile,
                &geometry,
                base_height,
                frame.grid_origin.to_array(),
                Some(&samples),
            )
        {
            continue;
        }
        // Flower masks use their own palette/outline; the ground sample is
        // required and emitted by the static terrain pass, not by this hull.
        let removable = decorative_cutout_mask(&samples, tile, tile, SolidKind::Flower)?;
        let (x0, x1, z0, z1) = geometry.bounds(tile.column as usize, tile.row as usize);
        let (u0, u1, v0, v1) = geometry.uv(tile.column as usize, tile.row as usize);
        let middle = upright_plane_z(SolidKind::Flower, z0, z1);
        append_masked_upright_hull(
            &mut textured,
            &mut solid_mesh,
            &removable,
            [
                x0,
                x1,
                base_height,
                base_height + geometry.tile_height,
                middle + upright_depth(SolidKind::Flower) * 0.5,
            ],
            [u0, u1, v0, v1],
            SolidKind::Flower,
        )?;
    }
    if sprout_pillar::pillar_map(&frame.map_id) {
        for &anchor in pillars {
            sprout_pillar::append(&mut textured, &geometry, &cells, anchor);
        }
    }
    if jump_changes_floor_level(&frame.map_id) {
        for surface in [&mut textured, &mut solid_mesh] {
            terraces::fit_animated_outdoor(
                surface,
                &frame.map_id,
                &cells,
                &geometry,
                frame.grid_origin.to_array(),
                &frame.jump_ledges,
                frame.terrace_datum.as_deref(),
            );
        }
    }
    if let Some(open) = train_open {
        if !train_station_scenery::append_selected_doors(
            &mut textured,
            &mut solid_mesh,
            frame,
            &cells,
            &geometry,
            open,
        ) {
            return Err(TerrainMeshError::InvalidTrainDoorSource);
        }
    }
    Ok((textured.into_mesh(), solid_mesh.into_mesh()))
}

pub(crate) fn animated_pillar_source(map: &str, source: &VisualTileSource) -> bool {
    sprout_pillar::animated_source(map, source)
}

include!("mesh/build_scene.rs");

fn celadon_hedge_placements(cells: &[&VisualTile], geometry: &GridGeometry) -> Vec<TreePlacement> {
    grouped_flat_card_placements(
        cells,
        geometry,
        crate::celadon_gym::GROUND_TILE,
        false,
        |source| {
            crate::celadon_gym::hedge_group(source).map(|group| {
                (
                    group.local_column,
                    group.local_row,
                    group.width,
                    group.height,
                )
            })
        },
    )
}

fn wise_trios_divider_placements(
    map_id: &str,
    cells: &[&VisualTile],
    geometry: &GridGeometry,
) -> Vec<TreePlacement> {
    grouped_flat_card_placements(
        cells,
        geometry,
        crate::wise_trios::FLOOR_TILE,
        false,
        |source| crate::wise_trios::divider_local(map_id, source),
    )
}

// The north/south source stripe is a plan-view fence run, not a row of
// south-facing standees. Reuse the atlas's two authored rail courses along Z.
fn append_johto_vertical_fences(
    mesh: &mut TerrainMeshData,
    images: &TerrainImageSamples,
    cells: &[&VisualTile],
    geometry: &GridGeometry,
    claimed: &mut [bool],
) -> Result<(), TerrainMeshError> {
    for tileset in ["johto", "johto_modern"] {
        let sample = |tile_index| {
            cells.iter().position(|tile| {
                tile.source.tileset_id.as_ref() == tileset && tile.source.tile_index == tile_index
            })
        };
        let (Some(upper), Some(lower), Some(ground)) = (sample(0x5a), sample(0x59), sample(0x06))
        else {
            continue;
        };
        let courses = [upper, lower];
        let masks = courses
            .map(|index| tile_rgba(images, cells[index]).map(|rgba| darker_palette_mask(rgba, 3)));
        let [upper_mask, lower_mask] = masks;
        let masks = [upper_mask?, lower_mask?];
        for (index, tile) in cells.iter().enumerate() {
            if claimed[index]
                || tile.source.tileset_id.as_ref() != tileset
                || tile.source.tile_index != 0x4a
                || !matches!(
                    tile.source.metatile_id,
                    0x40 | 0x42 | 0x44 | 0x46 | 0x48 | 0x4a
                )
            {
                continue;
            }
            let (x0, x1, z0, z1) = geometry.bounds(index % geometry.width, index / geometry.width);
            let plane_x = (x0 + x1) * 0.5;
            append_top(
                &mut mesh.textured,
                [x0, x1, z0, z1],
                0.0,
                geometry.uv(ground % geometry.width, ground / geometry.width),
            );
            let north_corner =
                matches!(tile.source.metatile_id, 0x40 | 0x42) && tile.source.subtile_row == 1;
            if north_corner {
                // This stripe replaces the lower horizontal course at the
                // elbow. Fill that face at the folded rail plane, not north of it.
                let (u0, u1, v0, v1) = geometry.uv(lower % geometry.width, lower / geometry.width);
                for py in 0..8 {
                    for px in 0..8 {
                        if !masks[1][py * 8 + px] {
                            continue;
                        }
                        let xa = x0 + (x1 - x0) * px as f32 / 8.0;
                        let xb = x0 + (x1 - x0) * (px + 1) as f32 / 8.0;
                        let ya = (7 - py) as f32 * geometry.tile_height / 8.0;
                        let yb = ya + geometry.tile_height / 8.0;
                        append_quad(
                            &mut mesh.textured,
                            [[xb, ya, z1], [xb, yb, z1], [xa, yb, z1], [xa, ya, z1]],
                            [0.0, 0.0, 1.0],
                            [
                                [lerp_pixel(u0, u1, px + 1), lerp_pixel(v0, v1, py + 1)],
                                [lerp_pixel(u0, u1, px + 1), lerp_pixel(v0, v1, py)],
                                [lerp_pixel(u0, u1, px), lerp_pixel(v0, v1, py)],
                                [lerp_pixel(u0, u1, px), lerp_pixel(v0, v1, py + 1)],
                            ],
                            TEXTURED_SHADE,
                        );
                    }
                }
                claimed[index] = true;
                continue;
            }
            let segments =
                if matches!(tile.source.metatile_id, 0x48 | 0x4a) && tile.source.subtile_row == 1 {
                    3
                } else {
                    1
                };
            if let Some(palette) =
                modeled_exteriors::fence_palette(images, &[cells[upper], cells[lower]])
            {
                for segment in 0..segments {
                    let za = z0 + segment as f32 * geometry.tile_height;
                    modeled_exteriors::append_vertical_fence(
                        mesh,
                        geometry,
                        index,
                        [za, za + geometry.tile_height],
                        plane_x,
                        palette,
                    );
                }
                claimed[index] = true;
                continue;
            }
            for segment in 0..segments {
                let segment_z = z0 + segment as f32 * geometry.tile_height;
                for (band, source_index) in courses.iter().copied().enumerate() {
                    let (u0, u1, v0, v1) =
                        geometry.uv(source_index % geometry.width, source_index / geometry.width);
                    for py in 0..8 {
                        for px in 0..8 {
                            if !masks[band][py * 8 + px] {
                                continue;
                            }
                            let za = segment_z + (z1 - z0) * px as f32 / 8.0;
                            let zb = segment_z + (z1 - z0) * (px + 1) as f32 / 8.0;
                            let ya = (16 - band * 8 - py - 1) as f32 * geometry.tile_height / 8.0;
                            let yb = ya + geometry.tile_height / 8.0;
                            append_quad(
                                &mut mesh.textured,
                                [
                                    [plane_x, ya, za],
                                    [plane_x, yb, za],
                                    [plane_x, yb, zb],
                                    [plane_x, ya, zb],
                                ],
                                [1.0, 0.0, 0.0],
                                [
                                    [lerp_pixel(u0, u1, px), lerp_pixel(v0, v1, py + 1)],
                                    [lerp_pixel(u0, u1, px), lerp_pixel(v0, v1, py)],
                                    [lerp_pixel(u0, u1, px + 1), lerp_pixel(v0, v1, py)],
                                    [lerp_pixel(u0, u1, px + 1), lerp_pixel(v0, v1, py + 1)],
                                ],
                                TEXTURED_SHADE,
                            );
                            append_quad(
                                &mut mesh.textured,
                                [
                                    [plane_x, ya, zb],
                                    [plane_x, yb, zb],
                                    [plane_x, yb, za],
                                    [plane_x, ya, za],
                                ],
                                [-1.0, 0.0, 0.0],
                                [
                                    [lerp_pixel(u0, u1, px + 1), lerp_pixel(v0, v1, py + 1)],
                                    [lerp_pixel(u0, u1, px + 1), lerp_pixel(v0, v1, py)],
                                    [lerp_pixel(u0, u1, px), lerp_pixel(v0, v1, py)],
                                    [lerp_pixel(u0, u1, px), lerp_pixel(v0, v1, py + 1)],
                                ],
                                TEXTURED_SHADE,
                            );
                        }
                    }
                }
            }
            claimed[index] = true;
        }
    }
    Ok(())
}

fn elite_four_gym_card_placements(
    map_id: &str,
    cells: &[&VisualTile],
    geometry: &GridGeometry,
) -> Vec<TreePlacement> {
    let ground_tile_index = crate::azalea_gym::ground_tile(map_id)
        .expect("caller must restrict Elite Four Gym card maps");
    let mut placements = Vec::new();
    if map_id == "AzaleaGym" {
        placements.extend(grouped_flat_card_placements(
            cells,
            geometry,
            crate::azalea_gym::GROUND_TILE,
            true,
            |source| {
                crate::azalea_gym::central_tree(source).map(|group| {
                    (
                        group.local_column,
                        group.local_row,
                        group.width,
                        group.height,
                    )
                })
            },
        ));
    }
    placements.extend(grouped_flat_card_placements(
        cells,
        geometry,
        ground_tile_index,
        false,
        |source| {
            crate::azalea_gym::display_box(source).map(|group| {
                (
                    group.local_column,
                    group.local_row,
                    group.width,
                    group.height,
                )
            })
        },
    ));
    placements
}

fn hall_of_fame_console_placements(
    cells: &[&VisualTile],
    geometry: &GridGeometry,
) -> Vec<TreePlacement> {
    grouped_flat_card_placements(
        cells,
        geometry,
        crate::hall_of_fame::FLOOR_TILE,
        false,
        |source| {
            crate::hall_of_fame::console_local(source).map(|(column, row)| (column, row, 2, 3))
        },
    )
}

fn violet_gym_card_placements(
    map_id: &str,
    cells: &[&VisualTile],
    geometry: &GridGeometry,
) -> Vec<TreePlacement> {
    grouped_flat_card_placements(
        cells,
        geometry,
        crate::violet_gym::GROUND_TILE,
        true,
        |source| {
            crate::violet_gym::card_group(map_id, source).map(|group| {
                (
                    group.local_column,
                    group.local_row,
                    group.width,
                    group.height,
                )
            })
        },
    )
}

fn cerulean_statue_placements(
    cells: &[&VisualTile],
    geometry: &GridGeometry,
) -> Vec<TreePlacement> {
    grouped_flat_card_placements(
        cells,
        geometry,
        crate::cerulean_gym::DECK_TILE,
        true,
        |source| crate::cerulean_gym::statue_local(source).map(|(column, row)| (column, row, 2, 4)),
    )
}

fn fuchsia_statue_placements(
    map_id: &str,
    cells: &[&VisualTile],
    geometry: &GridGeometry,
) -> Vec<TreePlacement> {
    grouped_flat_card_placements(
        cells,
        geometry,
        crate::fuchsia_gym::FLOOR_TILE,
        true,
        |source| {
            crate::fuchsia_gym::statue_local(map_id, source)
                .map(|(column, row)| (column, row, 2, 4))
        },
    )
}

fn celadon_statue_placements(
    map_id: &str,
    cells: &[&VisualTile],
    geometry: &GridGeometry,
) -> Vec<TreePlacement> {
    grouped_flat_card_placements(
        cells,
        geometry,
        crate::celadon_gym::STATUE_FLOOR_TILE,
        true,
        |source| {
            crate::celadon_gym::statue_local(map_id, source)
                .map(|(column, row)| (column, row, 2, 4))
        },
    )
}

fn vermilion_statue_placements(
    map_id: &str,
    cells: &[&VisualTile],
    geometry: &GridGeometry,
) -> Vec<TreePlacement> {
    grouped_flat_card_placements(
        cells,
        geometry,
        crate::vermilion_gym::FLOOR_TILE,
        true,
        |source| {
            crate::vermilion_gym::statue_local(map_id, source)
                .map(|(column, row)| (column, row, 2, 4))
        },
    )
}

fn viridian_statue_placements(
    map_id: &str,
    cells: &[&VisualTile],
    geometry: &GridGeometry,
) -> Vec<TreePlacement> {
    grouped_flat_card_placements(
        cells,
        geometry,
        crate::viridian_gym::FLOOR_TILE,
        true,
        |source| {
            crate::viridian_gym::statue_local(map_id, source)
                .map(|(column, row)| (column, row, 2, 4))
        },
    )
}

fn olivine_gym_boulder_placements(
    cells: &[&VisualTile],
    geometry: &GridGeometry,
) -> Vec<TreePlacement> {
    rounded_object_placements(grouped_flat_card_placements(
        cells,
        geometry,
        crate::olivine_gym::GROUND_TILE,
        true,
        |source| crate::olivine_gym::boulder_local(source).map(|(column, row)| (column, row, 2, 2)),
    ))
}

fn olivine_gym_statue_placements(
    map_id: &str,
    cells: &[&VisualTile],
    geometry: &GridGeometry,
) -> Vec<TreePlacement> {
    grouped_flat_card_placements(
        cells,
        geometry,
        crate::olivine_gym::GROUND_TILE,
        true,
        |source| {
            crate::olivine_gym::statue_local(map_id, source)
                .map(|(column, row)| (column, row, 2, 4))
        },
    )
}

fn tower_boulder_placements(cells: &[&VisualTile], geometry: &GridGeometry) -> Vec<TreePlacement> {
    rounded_object_placements(grouped_flat_card_placements(
        cells,
        geometry,
        crate::tower::TOWER_FLOOR_TILE,
        true,
        |source| crate::tower::boulder_local(source).map(|(column, row)| (column, row, 2, 2)),
    ))
}

fn saffron_gym_planter_placements(
    cells: &[&VisualTile],
    geometry: &GridGeometry,
) -> Vec<TreePlacement> {
    grouped_flat_card_placements(
        cells,
        geometry,
        crate::saffron_gym::FLOOR_TILE,
        true,
        |source| crate::saffron_gym::planter_local(source).map(|(column, row)| (column, row, 2, 4)),
    )
}

fn elite_four_room_boulder_placements(
    cells: &[&VisualTile],
    geometry: &GridGeometry,
) -> Vec<TreePlacement> {
    rounded_object_placements(grouped_flat_card_placements(
        cells,
        geometry,
        crate::elite_four_room::FLOOR_TILE,
        true,
        |source| {
            crate::elite_four_room::boulder_local(source).map(|(column, row)| (column, row, 2, 2))
        },
    ))
}

fn ice_path_boulder_placements(
    cells: &[&VisualTile],
    geometry: &GridGeometry,
) -> Vec<TreePlacement> {
    let mut placements = grouped_flat_card_placements(
        cells,
        geometry,
        crate::ice_path::CAVE_GROUND_TILE,
        true,
        |source| {
            crate::ice_path::boulder_local(source, crate::ice_path::BoulderBase::CaveGround)
                .map(|(column, row)| (column, row, 2, 2))
        },
    );
    placements.extend(grouped_flat_card_placements(
        cells,
        geometry,
        crate::ice_path::SMOOTH_ICE_TILE,
        true,
        |source| {
            crate::ice_path::boulder_local(source, crate::ice_path::BoulderBase::SmoothIce)
                .map(|(column, row)| (column, row, 2, 2))
        },
    ));
    placements.extend(grouped_flat_card_placements(
        cells,
        geometry,
        crate::ice_path::CAVE_GROUND_TILE,
        true,
        |source| {
            crate::ice_path::boulder_local(source, crate::ice_path::BoulderBase::UpperRight)
                .map(|(column, row)| (column, row, 2, 2))
        },
    ));
    rounded_object_placements(placements)
}

fn ruins_statue_placements(cells: &[&VisualTile], geometry: &GridGeometry) -> Vec<TreePlacement> {
    grouped_flat_card_placements(
        cells,
        geometry,
        crate::ruins_of_alph::FLOOR_TILE,
        true,
        |source| {
            crate::ruins_of_alph::statue_local(source).map(|(column, row)| (column, row, 2, 4))
        },
    )
}

fn power_plant_plant_placements(
    map_id: &str,
    cells: &[&VisualTile],
    geometry: &GridGeometry,
) -> Vec<TreePlacement> {
    grouped_flat_card_placements(
        cells,
        geometry,
        crate::power_plant::FLOOR_TILE,
        true,
        |source| {
            crate::power_plant::plant_local(map_id, source).map(|(column, row)| (column, row, 2, 4))
        },
    )
}

fn rocket_base_plant_placements(
    map_id: &str,
    cells: &[&VisualTile],
    geometry: &GridGeometry,
) -> Vec<TreePlacement> {
    grouped_flat_card_placements(
        cells,
        geometry,
        crate::rocket_base::FLOOR_TILE,
        true,
        |source| {
            crate::rocket_base::plant_local(map_id, source).map(|(column, row)| (column, row, 2, 3))
        },
    )
}

fn rounded_object_placements(mut placements: Vec<TreePlacement>) -> Vec<TreePlacement> {
    for placement in &mut placements {
        placement.rounded = true;
    }
    placements
}

fn thin_object_placements(
    mut placements: Vec<TreePlacement>,
    geometry: &GridGeometry,
) -> Vec<TreePlacement> {
    for placement in &mut placements {
        placement.remove_all_ground = true;
        placement.card_thickness = geometry.tile_height * 0.125;
    }
    placements
}

fn ice_path_edge_rock_placements(
    cells: &[&VisualTile],
    geometry: &GridGeometry,
) -> Vec<TreePlacement> {
    let mut placements = Vec::new();
    for kind in [
        crate::ice_path::EdgeRockKind::Left,
        crate::ice_path::EdgeRockKind::Right,
        crate::ice_path::EdgeRockKind::Single,
    ] {
        placements.extend(grouped_flat_card_placements(
            cells,
            geometry,
            crate::ice_path::CAVE_GROUND_TILE,
            true,
            |source| {
                crate::ice_path::edge_rock_local(source).and_then(|(source_kind, column, row)| {
                    (source_kind == kind).then_some((column, row, 2, 2))
                })
            },
        ));
    }
    placements.sort_by_key(|placement| (placement.row, placement.column));
    rounded_object_placements(placements)
}

fn cave_small_rock_placements(
    cells: &[&VisualTile],
    geometry: &GridGeometry,
) -> Vec<TreePlacement> {
    rounded_object_placements(grouped_flat_card_placements(
        cells,
        geometry,
        0x01,
        false,
        |source| crate::cave::small_rock_local(source).map(|(column, row)| (column, row, 2, 2)),
    ))
}

fn diagonal_cave_corner_placements(
    cells: &[&VisualTile],
    geometry: &GridGeometry,
) -> Vec<DiagonalCaveCornerPlacement> {
    let mut placements = Vec::new();
    for (index, cell) in cells.iter().enumerate() {
        let Some((corner, local_column, local_row)) =
            crate::cave::diagonal_corner_local(&cell.source)
        else {
            continue;
        };
        if local_column != 0 || local_row != 0 {
            continue;
        }
        let column = index % geometry.width;
        let row = index / geometry.width;
        if column + 2 > geometry.width || row + 2 > geometry.height {
            continue;
        }
        let complete = (0..2).all(|dy| {
            (0..2).all(|dx| {
                let source = &cells[(row + dy) * geometry.width + column + dx].source;
                crate::cave::diagonal_corner_local(source) == Some((corner, dx as u8, dy as u8))
            })
        });
        if complete {
            placements.push(DiagonalCaveCornerPlacement {
                column,
                row,
                corner,
            });
        }
    }
    placements
}

fn append_diagonal_cave_corner(
    mesh: &mut TerrainMeshData,
    cells: &[&VisualTile],
    shapes: &[CellShape],
    geometry: &GridGeometry,
    placement: DiagonalCaveCornerPlacement,
    claimed: &mut [bool],
) -> Result<(), TerrainMeshError> {
    let ground_index = authored_surface_cell(cells, shapes, 0x16, None, 0.0, geometry.tile_height)
        .ok_or(TerrainMeshError::MissingGroundSample {
            column: placement.column as u32,
            row: placement.row as u32,
            tile_index: 0x16,
        })?;
    for dy in 0..2 {
        for dx in 0..2 {
            let column = placement.column + dx;
            let row = placement.row + dy;
            claimed[row * geometry.width + column] = true;
            append_top(
                &mut mesh.textured,
                geometry.bounds(column, row).into(),
                0.0,
                geometry.uv(ground_index % geometry.width, ground_index / geometry.width),
            );
        }
    }

    let (x0, _, z0, _) = geometry.bounds(placement.column, placement.row);
    let (_, x1, _, z1) = geometry.bounds(placement.column + 1, placement.row + 1);
    let height =
        crate::cave::rock_height(&cells[placement.row * geometry.width + placement.column].source)
            * geometry.tile_height
            / SOURCE_TILE_HEIGHT;
    let (u0, _, v0, _) = geometry.uv(placement.column, placement.row);
    let (_, u1, _, v1) = geometry.uv(placement.column + 1, placement.row + 1);

    let bevel = geometry.tile_width * 0.5;
    let (cap, face, south, side, side_normal) = match placement.corner {
        crate::cave::DiagonalCorner::SouthEast => (
            [
                ([x1, height, z0], [u1, v0]),
                ([x1, height, z1], [u1, v1]),
                ([x0, height, z1], [u0, v1]),
            ],
            [
                [x1 - bevel, 0.0, z0 - bevel],
                [x1, height, z0],
                [x0, height, z1],
                [x0 - bevel, 0.0, z1 - bevel],
            ],
            [
                [x0 - bevel, 0.0, z1 - bevel],
                [x0, height, z1],
                [x1, height, z1],
                [x1, 0.0, z1],
            ],
            [
                [x1, 0.0, z1],
                [x1, height, z1],
                [x1, height, z0],
                [x1 - bevel, 0.0, z0 - bevel],
            ],
            [1.0, 0.0, 0.0],
        ),
        crate::cave::DiagonalCorner::SouthWest => (
            [
                ([x0, height, z0], [u0, v0]),
                ([x1, height, z1], [u1, v1]),
                ([x0, height, z1], [u0, v1]),
            ],
            [
                [x0 + bevel, 0.0, z0 - bevel],
                [x1 + bevel, 0.0, z1 - bevel],
                [x1, height, z1],
                [x0, height, z0],
            ],
            [
                [x0, 0.0, z1],
                [x0, height, z1],
                [x1, height, z1],
                [x1 + bevel, 0.0, z1 - bevel],
            ],
            [
                [x0 + bevel, 0.0, z0 - bevel],
                [x0, height, z0],
                [x0, height, z1],
                [x0, 0.0, z1],
            ],
            [-1.0, 0.0, 0.0],
        ),
    };
    append_polygon(&mut mesh.textured, &cap, [0.0, 1.0, 0.0], BANK_TOP_SHADE);
    let edge_a =
        bevy::prelude::Vec3::from_array(face[1]) - bevy::prelude::Vec3::from_array(face[0]);
    let edge_b =
        bevy::prelude::Vec3::from_array(face[2]) - bevy::prelude::Vec3::from_array(face[0]);
    append_quad(
        &mut mesh.textured,
        face,
        edge_a.cross(edge_b).normalize().to_array(),
        [[u0, v1], [u0, v0], [u1, v0], [u1, v1]],
        TEXTURED_SHADE,
    );
    // Close the diagonal with one-pixel strips from the live authored art.
    // A fixed solid color ignored the active cave palette and appeared as a
    // tan flyaway triangle at exposed corners.
    let pixel_u = (u1 - u0) / (2 * SOURCE_TILE_PIXELS) as f32;
    let pixel_v = (v1 - v0) / (2 * SOURCE_TILE_PIXELS) as f32;
    append_quad(
        &mut mesh.textured,
        south,
        [0.0, 0.0, 1.0],
        [[u0, v1], [u0, v1 - pixel_v], [u1, v1 - pixel_v], [u1, v1]],
        TEXTURED_SHADE,
    );
    let side_uv = match placement.corner {
        crate::cave::DiagonalCorner::SouthEast => {
            [[u1 - pixel_u, v1], [u1 - pixel_u, v0], [u1, v0], [u1, v1]]
        }
        crate::cave::DiagonalCorner::SouthWest => {
            [[u0 + pixel_u, v0], [u0, v0], [u0, v1], [u0 + pixel_u, v1]]
        }
    };
    append_quad(
        &mut mesh.textured,
        side,
        side_normal,
        side_uv,
        TEXTURED_SHADE,
    );
    Ok(())
}

fn casino_terminal_placements(
    cells: &[&VisualTile],
    geometry: &GridGeometry,
) -> Vec<TreePlacement> {
    grouped_flat_card_placements(cells, geometry, 0x01, true, |source| {
        crate::casino::terminal_local(source).map(|(column, row)| (column, row, 2, 2))
    })
}

fn casino_slot_machine_placements(
    cells: &[&VisualTile],
    geometry: &GridGeometry,
) -> Vec<TreePlacement> {
    grouped_flat_card_placements(cells, geometry, 0x01, false, |source| {
        crate::casino::slot_machine_local(source).map(|(column, row)| (column, row, 2, 2))
    })
    .into_iter()
    .map(|mut placement| {
        placement.remove_all_ground = true;
        placement
    })
    .collect()
}

fn casino_plant_placements(cells: &[&VisualTile], geometry: &GridGeometry) -> Vec<TreePlacement> {
    grouped_flat_card_placements(cells, geometry, 0x01, true, |source| {
        crate::casino::plant_local(source).map(|(column, row)| (column, row, 2, 4))
    })
}

fn player_room_fixture_placements(
    cells: &[&VisualTile],
    geometry: &GridGeometry,
) -> Vec<TreePlacement> {
    let mut placements = grouped_flat_card_placements(cells, geometry, 0x02, true, |source| {
        crate::interior::player_room_fixture_group(source).map(|(column, row, width, height)| {
            (column, row, usize::from(width), usize::from(height))
        })
    });
    for placement in &mut placements {
        placement.card_thickness = geometry.tile_height;
        placement.remove_all_ground = true;
    }
    placements
}

fn player_room_pc_monitor_placements(
    cells: &[&VisualTile],
    geometry: &GridGeometry,
) -> Vec<TreePlacement> {
    let mut placements = grouped_flat_card_placements(cells, geometry, 0x02, true, |source| {
        crate::interior::player_room_pc_monitor_local(source)
            .map(|(column, row)| (column, row, 2, 2))
    });
    for placement in &mut placements {
        placement.card_thickness = geometry.tile_height;
        placement.remove_all_ground = true;
    }
    placements
}

fn player_room_pc_keyboard_placements(
    cells: &[&VisualTile],
    geometry: &GridGeometry,
) -> Vec<TreePlacement> {
    grouped_flat_card_placements(cells, geometry, 0x02, false, |source| {
        crate::interior::player_room_pc_keyboard_local(source)
            .map(|(column, row)| (column, row, 2, 1))
    })
}

/// Straight stone perimeter blocks face the neighboring authored walkway.
/// Mixed window/green courses and corners retain their existing treatment.
fn append_lighthouse_side_walls(
    mesh: &mut TerrainMeshData,
    cells: &[&VisualTile],
    geometry: &GridGeometry,
    claimed: &mut [bool],
) {
    let Some(ground) = cells.iter().position(|tile| {
        tile.source.tileset_id.as_ref() == "lighthouse"
            && tile.source.metatile_id == 0x27
            && tile.source.tile_index == 0x2e
    }) else {
        return;
    };
    for (index, tile) in cells.iter().enumerate() {
        let source = &tile.source;
        if source.tileset_id.as_ref() != "lighthouse"
            || source.metatile_id != 0x3e
            || source.subtile_column != 0
            || source.subtile_row != 0
        {
            continue;
        }
        let column = index % geometry.width;
        let row = index / geometry.width;
        if column + 4 > geometry.width || row + 4 > geometry.height {
            continue;
        }
        let complete = (0..4).all(|y| {
            (0..4).all(|x| {
                let i = (row + y) * geometry.width + column + x;
                let s = &cells[i].source;
                !claimed[i]
                    && s.tileset_id == source.tileset_id
                    && s.metatile_id == 0x3e
                    && s.subtile_column as usize == x
                    && s.subtile_row as usize == y
            })
        });
        if !complete {
            continue;
        }
        let floor_at = |x: usize, y: usize| {
            let s = &cells[y * geometry.width + x].source;
            s.tileset_id.as_ref() == "lighthouse" && s.metatile_id == 0x27
        };
        // A horizontal floor neighbor makes this a corner, outside this pass.
        if (row > 0 && (0..4).any(|x| floor_at(column + x, row - 1)))
            || (row + 4 < geometry.height && (0..4).any(|x| floor_at(column + x, row + 4)))
        {
            continue;
        }
        let west = column > 0 && (0..4).all(|y| floor_at(column - 1, row + y));
        let east = column + 4 < geometry.width && (0..4).all(|y| floor_at(column + 4, row + y));
        if !west && !east {
            continue;
        }
        let (x0, _, z0, _) = geometry.bounds(column, row);
        let (_, x1, _, z1) = geometry.bounds(column + 3, row + 3);
        let (u0, _, v0, _) = geometry.uv(column, row);
        let (_, u1, _, v1) = geometry.uv(column + 3, row + 3);
        let height = 4.0 * geometry.tile_height;
        for (enabled, vertices, normal) in [
            (
                east,
                [
                    [x1, 0.0, z0],
                    [x1, height, z0],
                    [x1, height, z1],
                    [x1, 0.0, z1],
                ],
                [1.0, 0.0, 0.0],
            ),
            (
                west,
                [
                    [x0, 0.0, z1],
                    [x0, height, z1],
                    [x0, height, z0],
                    [x0, 0.0, z0],
                ],
                [-1.0, 0.0, 0.0],
            ),
        ] {
            if enabled {
                append_quad(
                    &mut mesh.textured,
                    vertices,
                    normal,
                    [[u0, v1], [u0, v0], [u1, v0], [u1, v1]],
                    TEXTURED_SHADE,
                );
            }
        }
        for y in 0..4 {
            for x in 0..4 {
                claimed[(row + y) * geometry.width + column + x] = true;
                append_top(
                    &mut mesh.textured,
                    geometry.bounds(column + x, row + y).into(),
                    0.0,
                    geometry.uv(ground % geometry.width, ground / geometry.width),
                );
            }
        }
    }
}

fn player_bed_placements(cells: &[&VisualTile], geometry: &GridGeometry) -> Vec<TreePlacement> {
    grouped_flat_card_placements(cells, geometry, 0x01, false, |source| {
        crate::interior::player_bed_local(source).map(|(column, row)| (column, row, 2, 4))
    })
}

fn mr_pokemon_work_counter_placements(
    map_id: &str,
    cells: &[&VisualTile],
    geometry: &GridGeometry,
) -> Vec<TreePlacement> {
    grouped_flat_card_placements(cells, geometry, 0x26, false, |source| {
        crate::interior::mr_pokemon_work_counter_local(map_id, source)
            .map(|(column, row)| (column, row, 4, 2))
    })
}

fn house_display_table_placements(
    cells: &[&VisualTile],
    geometry: &GridGeometry,
) -> Vec<TreePlacement> {
    grouped_flat_card_placements(
        cells,
        geometry,
        crate::house::HOUSE_FLOOR_TILE,
        false,
        |source| crate::house::display_table_local(source).map(|(column, row)| (column, row, 2, 2)),
    )
}

fn append_player_bed_card(
    mesh: &mut TerrainMeshData,
    cells: &[&VisualTile],
    shapes: &[CellShape],
    geometry: &GridGeometry,
    placement: TreePlacement,
    claimed: &mut [bool],
) -> Result<(), TerrainMeshError> {
    if mesh.footing_heights.len() < cells.len() {
        mesh.footing_heights.resize(cells.len(), 0.0);
    }
    let ground_index = authored_surface_cell(cells, shapes, 0x01, None, 0.0, geometry.tile_height)
        .ok_or(TerrainMeshError::MissingGroundSample {
            column: placement.column as u32,
            row: placement.row as u32,
            tile_index: 0x01,
        })?;
    // Bedroom beds are drawn from above.  Keep the complete mattress art on
    // one shallow horizontal surface; pitching the four source rows made the
    // bed read as a loose board leaning out of the room.
    let bed_height = 7.0 * geometry.tile_height / SOURCE_TILE_HEIGHT;
    for local_row in 0..placement.height {
        for local_column in 0..placement.width {
            let column = placement.column + local_column;
            let row = placement.row + local_row;
            let index = row * geometry.width + column;
            claimed[index] = true;
            mesh.footing_heights[index] = bed_height;
            let (x0, x1, z0, z1) = geometry.bounds(column, row);
            append_top(
                &mut mesh.textured,
                [x0, x1, z0, z1],
                0.0,
                geometry.uv(ground_index % geometry.width, ground_index / geometry.width),
            );
            append_top(
                &mut mesh.textured,
                [x0, x1, z0, z1],
                bed_height,
                geometry.uv(column, row),
            );
        }
    }

    let x0 = geometry.origin_x + placement.column as f32 * geometry.tile_width;
    let x1 = x0 + placement.width as f32 * geometry.tile_width;
    let z0 = geometry.origin_z + placement.row as f32 * geometry.tile_height;
    let z1 = z0 + placement.height as f32 * geometry.tile_height;
    for (vertices, normal, direction) in [
        (
            [
                [x0, 0.0, z1],
                [x0, bed_height, z1],
                [x0, bed_height, z0],
                [x0, 0.0, z0],
            ],
            [-1.0, 0.0, 0.0],
            Direction::West,
        ),
        (
            [
                [x1, 0.0, z0],
                [x1, bed_height, z0],
                [x1, bed_height, z1],
                [x1, 0.0, z1],
            ],
            [1.0, 0.0, 0.0],
            Direction::East,
        ),
        (
            [
                [x1, 0.0, z0],
                [x0, 0.0, z0],
                [x0, bed_height, z0],
                [x1, bed_height, z0],
            ],
            [0.0, 0.0, -1.0],
            Direction::North,
        ),
    ] {
        append_solid_quad(
            &mut mesh.solid,
            vertices,
            normal,
            solid_color(SolidKind::Prop, direction),
        );
    }

    // A bed's visible foot is the lower lip of the source drawing, not a
    // generated neutral wall. Crop the last seven source-pixel rows from the
    // southern source cells and stand those rows up exactly once.
    let source_row = placement.row + placement.height - 1;
    for local_column in 0..placement.width {
        let column = placement.column + local_column;
        let cell_x0 = geometry.origin_x + column as f32 * geometry.tile_width;
        let cell_x1 = cell_x0 + geometry.tile_width;
        let (u0, u1, v0, v1) = geometry.uv(column, source_row);
        let cropped_v0 = v0 + (v1 - v0) / SOURCE_TILE_PIXELS as f32;
        append_quad(
            &mut mesh.textured,
            [
                [cell_x0, 0.0, z1],
                [cell_x1, 0.0, z1],
                [cell_x1, bed_height, z1],
                [cell_x0, bed_height, z1],
            ],
            [0.0, 0.0, 1.0],
            [[u0, v1], [u1, v1], [u1, cropped_v0], [u0, cropped_v0]],
            TEXTURED_SHADE,
        );
    }
    Ok(())
}

fn append_player_room_wall(
    mesh: &mut TerrainMeshData,
    cells: &[&VisualTile],
    shapes: &[CellShape],
    geometry: &GridGeometry,
    claimed: &mut [bool],
) -> Result<(), TerrainMeshError> {
    const WALL_BANDS: usize = 4;
    // The visual grid includes a camera halo before map row zero. Find the
    // first authored room-block row instead of treating that halo boundary as
    // the wall seam. Player's Room's north wall is one complete 4x4 metatile
    // course. Its top collision quadrants are WALL and its bottom quadrants
    // are FLOOR, so only the first two source rows belong on the vertical
    // plane; folding all four rows visibly turns the striped floor upright.
    let wall_origin = (0..geometry.height).find_map(|row| {
        (0..=geometry.width.saturating_sub(16)).find_map(|column| {
            (0..16)
                .all(|offset| {
                    let source = &cells[row * geometry.width + column + offset].source;
                    source.metatile_id != 0
                        && usize::from(source.subtile_column) == offset % 4
                        && source.subtile_row == 0
                })
                .then_some((column, row))
        })
    });
    let (wall_start_column, wall_start_row) =
        wall_origin.ok_or(TerrainMeshError::MissingGroundSample {
            column: 0,
            row: 0,
            tile_index: 0x01,
        })?;
    let seam_row = (wall_start_row + 2).min(geometry.height);
    // Wall-mounted art and the staircase card terminate at this same authored
    // seam. Recess the architectural plane slightly so those independent
    // cards remain visible instead of z-fighting with or disappearing behind
    // the wall.
    let plane_z =
        geometry.origin_z + seam_row as f32 * geometry.tile_height - geometry.tile_height * 0.08;
    let clean_wall_samples = std::array::from_fn::<_, 4, _>(|subtile_column| {
        cells.iter().position(|tile| {
            tile.source.metatile_id == 0x04
                && usize::from(tile.source.subtile_column) == subtile_column
                && tile.source.subtile_row == 0
        })
    });
    for row in 0..wall_start_row {
        for column in 0..geometry.width {
            claimed[row * geometry.width + column] = true;
        }
    }
    let room_columns = wall_start_column..wall_start_column + 16;
    for column in room_columns {
        if (wall_start_row..seam_row).any(|row| {
            crate::interior::player_room_stair_local(&cells[row * geometry.width + column].source)
                .is_some()
        }) {
            continue;
        }
        let x0 = geometry.origin_x + column as f32 * geometry.tile_width;
        let x1 = x0 + geometry.tile_width;
        for row in wall_start_row..seam_row {
            let index = row * geometry.width + column;
            let already_claimed = claimed[index];
            // Furniture cards already own their pixels. The remaining cells
            // are the actual authored wall artwork and must be lifted from the
            // floor, not replaced with a synthetic panel texture.
            if already_claimed || shapes[index] != CellShape::Flat {
                continue;
            }
            claimed[index] = true;
        }
        // Continue the authored wall pattern only to the same four-tile
        // architectural height used by the other house interiors. Repeating
        // this strip ten times produced an 80px tower behind the player's
        // bedroom even though Crystal draws the same compact room course as
        // the neighboring fixtures.
        for band in 0..WALL_BANDS {
            let Some(sample_index) = clean_wall_samples[column % 4] else {
                continue;
            };
            let source_column = sample_index % geometry.width;
            let source_row = sample_index / geometry.width;
            let y0 = band as f32 * geometry.tile_height;
            let y1 = y0 + geometry.tile_height;
            let (u0, u1, v0, v1) = geometry.uv(source_column, source_row);
            append_quad(
                &mut mesh.textured,
                [
                    [x1, y0, plane_z],
                    [x1, y1, plane_z],
                    [x0, y1, plane_z],
                    [x0, y0, plane_z],
                ],
                [0.0, 0.0, 1.0],
                [[u1, v1], [u1, v0], [u0, v0], [u0, v1]],
                TEXTURED_SHADE,
            );
        }
    }
    Ok(())
}

fn pokecom_workstation_placements(
    map_id: &str,
    cells: &[&VisualTile],
    geometry: &GridGeometry,
) -> Vec<TreePlacement> {
    grouped_flat_card_placements(
        cells,
        geometry,
        crate::pokecom::WORKSTATION_FLOOR_TILE,
        true,
        |source| {
            crate::pokecom::workstation_local(map_id, source)
                .map(|(column, row)| (column, row, 2, 3))
        },
    )
}

fn pokecom_plant_placements(
    map_id: &str,
    cells: &[&VisualTile],
    geometry: &GridGeometry,
) -> Vec<TreePlacement> {
    grouped_flat_card_placements(
        cells,
        geometry,
        crate::pokecom::PLANT_FLOOR_TILE,
        true,
        |source| {
            crate::pokecom::plant_local(map_id, source).map(|(column, row)| (column, row, 2, 3))
        },
    )
}

fn pokecom_chair_placements(
    map_id: &str,
    cells: &[&VisualTile],
    geometry: &GridGeometry,
) -> Vec<TreePlacement> {
    grouped_flat_card_placements(
        cells,
        geometry,
        crate::pokecom::PLANT_FLOOR_TILE,
        true,
        |source| {
            crate::pokecom::chair_local(map_id, source).map(|(column, row)| (column, row, 2, 2))
        },
    )
}

fn train_station_seat_placements(
    map_id: &str,
    cells: &[&VisualTile],
    geometry: &GridGeometry,
) -> Vec<TreePlacement> {
    grouped_flat_card_placements(
        cells,
        geometry,
        crate::train_station::FLOOR_TILE,
        true,
        |source| {
            crate::train_station::seat_local(map_id, source)
                .map(|(column, row)| (column, row, 2, 2))
        },
    )
}

fn ship_stool_placements(
    map_id: &str,
    cells: &[&VisualTile],
    geometry: &GridGeometry,
) -> Vec<TreePlacement> {
    grouped_flat_card_placements(
        cells,
        geometry,
        crate::ship::CABIN_FLOOR_TILE,
        true,
        |source| crate::ship::stool_local(map_id, source).map(|(column, row)| (column, row, 2, 2)),
    )
}

fn ship_rack_placements(
    map_id: &str,
    cells: &[&VisualTile],
    geometry: &GridGeometry,
) -> Vec<TreePlacement> {
    grouped_flat_card_placements(
        cells,
        geometry,
        crate::ship::CABIN_FLOOR_TILE,
        false,
        |source| crate::ship::rack_local(map_id, source).map(|(column, row)| (column, row, 2, 4)),
    )
}

fn park_bench_placements(cells: &[&VisualTile], geometry: &GridGeometry) -> Vec<TreePlacement> {
    grouped_flat_card_placements(
        cells,
        geometry,
        crate::park::PARK_PLAZA_GROUND_TILE,
        false,
        |source| crate::park::bench_local(source).map(|(column, row)| (column, row, 4, 3)),
    )
}

fn kanto_round_barrier_placements(
    cells: &[&VisualTile],
    geometry: &GridGeometry,
) -> Vec<TreePlacement> {
    grouped_flat_card_placements(cells, geometry, 0x2c, true, |source| {
        crate::kanto_cliff::round_barrier_local(source).map(|(column, row)| (column, row, 2, 2))
    })
}

fn kanto_shoreline_round_barrier_placements(
    cells: &[&VisualTile],
    geometry: &GridGeometry,
) -> Vec<TreePlacement> {
    grouped_flat_card_placements(cells, geometry, 0x14, true, |source| {
        crate::kanto_cliff::shoreline_round_barrier_local(source)
            .map(|(column, row)| (column, row, 2, 2))
    })
    .into_iter()
    .map(|mut placement| {
        placement.base_height = crate::profile::WATER_HEIGHT;
        placement
    })
    .collect()
}

fn ship_barrel_placements(
    map_id: &str,
    cells: &[&VisualTile],
    geometry: &GridGeometry,
) -> Vec<TreePlacement> {
    grouped_flat_card_placements(
        cells,
        geometry,
        crate::ship::CABIN_FLOOR_TILE,
        true,
        |source| crate::ship::barrel_local(map_id, source).map(|(column, row)| (column, row, 2, 2)),
    )
}

fn train_station_planter_placements(
    map_id: &str,
    cells: &[&VisualTile],
    geometry: &GridGeometry,
) -> Vec<TreePlacement> {
    grouped_flat_card_placements(
        cells,
        geometry,
        crate::train_station::FLOOR_TILE,
        true,
        |source| {
            crate::train_station::planter_local(map_id, source)
                .map(|(column, row)| (column, row, 2, 4))
        },
    )
}

fn train_station_gate_placements(
    map_id: &str,
    cells: &[&VisualTile],
    geometry: &GridGeometry,
) -> Vec<TreePlacement> {
    grouped_flat_card_placements(cells, geometry, 0x3e, true, |source| {
        crate::train_station::gate_local(map_id, source).map(|(column, row)| (column, row, 2, 4))
    })
}

fn warehouse_crate_placements(
    map_id: &str,
    cells: &[&VisualTile],
    geometry: &GridGeometry,
) -> Vec<TreePlacement> {
    let Some(floor_tile) = crate::warehouse::floor_tile(map_id) else {
        return Vec::new();
    };
    grouped_flat_card_placements(cells, geometry, floor_tile, false, |source| {
        crate::warehouse::crate_local(map_id, source).map(|(column, row)| (column, row, 2, 2))
    })
}

fn append_warehouse_crate(
    mesh: &mut TerrainMeshData,
    cells: &[&VisualTile],
    geometry: &GridGeometry,
    placement: TreePlacement,
    claimed: &mut [bool],
) -> Result<(), TerrainMeshError> {
    let ground = cells
        .iter()
        .position(|tile| tile.source.tile_index == placement.ground_tile_index)
        .ok_or(TerrainMeshError::MissingGroundSample {
            column: placement.column as u32,
            row: placement.row as u32,
            tile_index: placement.ground_tile_index,
        })?;
    let ground_uv = geometry.uv(ground % geometry.width, ground / geometry.width);
    let first = geometry.bounds(placement.column, placement.row);
    let last = geometry.bounds(placement.column + 1, placement.row);
    let x0 = first.0;
    let x1 = last.1;
    let rear_z = first.2;
    let front_z = first.3;
    let height = crate::warehouse::CRATE_HEIGHT * geometry.tile_height / SOURCE_TILE_HEIGHT;

    for row in placement.row..placement.row + 2 {
        for column in placement.column..placement.column + 2 {
            let index = row * geometry.width + column;
            claimed[index] = true;
            let bounds = geometry.bounds(column, row);
            append_top(
                &mut mesh.textured,
                [bounds.0, bounds.1, bounds.2, bounds.3],
                0.0,
                ground_uv,
            );
        }
    }
    for local_column in 0..2 {
        let column = placement.column + local_column;
        let bounds = geometry.bounds(column, placement.row);
        append_top_shaded(
            &mut mesh.textured,
            [bounds.0, bounds.1, rear_z, front_z],
            height,
            geometry.uv(column, placement.row),
            [0.94, 0.94, 0.94, 1.0],
        );
        let face_uv = geometry.uv(column, placement.row + 1);
        append_quad(
            &mut mesh.textured,
            [
                [bounds.0, 0.0, front_z],
                [bounds.1, 0.0, front_z],
                [bounds.1, height, front_z],
                [bounds.0, height, front_z],
            ],
            [0.0, 0.0, 1.0],
            [
                [face_uv.0, face_uv.3],
                [face_uv.1, face_uv.3],
                [face_uv.1, face_uv.2],
                [face_uv.0, face_uv.2],
            ],
            TEXTURED_SHADE,
        );
    }
    let left_uv = geometry.uv(placement.column, placement.row + 1);
    let right_uv = geometry.uv(placement.column + 1, placement.row + 1);
    append_quad(
        &mut mesh.textured,
        [
            [x0, 0.0, rear_z],
            [x0, 0.0, front_z],
            [x0, height, front_z],
            [x0, height, rear_z],
        ],
        [-1.0, 0.0, 0.0],
        [
            [left_uv.0, left_uv.3],
            [left_uv.1, left_uv.3],
            [left_uv.1, left_uv.2],
            [left_uv.0, left_uv.2],
        ],
        [0.78, 0.78, 0.78, 1.0],
    );
    append_quad(
        &mut mesh.textured,
        [
            [x1, 0.0, front_z],
            [x1, 0.0, rear_z],
            [x1, height, rear_z],
            [x1, height, front_z],
        ],
        [1.0, 0.0, 0.0],
        [
            [right_uv.0, right_uv.3],
            [right_uv.1, right_uv.3],
            [right_uv.1, right_uv.2],
            [right_uv.0, right_uv.2],
        ],
        [0.84, 0.84, 0.84, 1.0],
    );
    Ok(())
}

fn house_plant_placements(cells: &[&VisualTile], geometry: &GridGeometry) -> Vec<TreePlacement> {
    grouped_flat_card_placements(
        cells,
        geometry,
        crate::house::HOUSE_FLOOR_TILE,
        true,
        |source| crate::house::plant_local(source).map(|(column, row)| (column, row, 2, 4)),
    )
}

fn house_upright_fixture_placements(
    cells: &[&VisualTile],
    geometry: &GridGeometry,
) -> Vec<TreePlacement> {
    let mut placements = grouped_flat_card_placements(
        cells,
        geometry,
        crate::house::HOUSE_FLOOR_TILE,
        false,
        crate::house::upright_fixture_local,
    );
    // These fixtures occupy their complete rectangular drawings. Remove only
    // exact floor-colored pixels; boundary-color flooding would eat cabinet
    // corners that legitimately share a palette shade with the room.
    for placement in &mut placements {
        placement.remove_all_ground = true;
        placement.card_thickness = geometry.tile_height * 0.125;
    }
    placements
}

fn house_bookcase_placements(cells: &[&VisualTile], geometry: &GridGeometry) -> Vec<TreePlacement> {
    grouped_flat_card_placements(
        cells,
        geometry,
        crate::house::HOUSE_FLOOR_TILE,
        false,
        |source| crate::house::bookcase_local(source).map(|(column, row)| (column, row, 2, 4)),
    )
}

fn traditional_gift_shop_shelf_placements(
    map_id: &str,
    cells: &[&VisualTile],
    geometry: &GridGeometry,
) -> Vec<TreePlacement> {
    grouped_flat_card_placements(
        cells,
        geometry,
        crate::house::TRADITIONAL_HOUSE_FLOOR_TILE,
        false,
        |source| {
            crate::house::traditional_gift_shop_shelf_local(map_id, source)
                .map(|(column, row)| (column, row, 4, 4))
        },
    )
}

// The upper source band is a plan view of the burners/basin. Fold it onto
// the top of the cabinet; only the lower band is a vertical facade.
fn append_kitchen_fixture(
    mesh: &mut TerrainMeshData,
    geometry: &GridGeometry,
    placement: TreePlacement,
    claimed: &mut [bool],
) {
    let h = geometry.tile_height;
    let z1 = geometry.origin_z + (placement.row + 2) as f32 * h;
    let z0 = z1 - h;
    for col in 0..2 {
        let column = placement.column + col;
        let x0 = geometry.origin_x + column as f32 * geometry.tile_width;
        let x1 = x0 + geometry.tile_width;
        append_top(
            &mut mesh.textured,
            [x0, x1, z0, z1],
            h,
            geometry.uv(column, placement.row),
        );
        let (u0, u1, v0, v1) = geometry.uv(column, placement.row + 1);
        append_quad(
            &mut mesh.textured,
            [[x1, 0.0, z1], [x1, h, z1], [x0, h, z1], [x0, 0.0, z1]],
            [0.0, 0.0, 1.0],
            [[u1, v1], [u1, v0], [u0, v0], [u0, v1]],
            TEXTURED_SHADE,
        );
        append_quad(
            &mut mesh.textured,
            [[x0, 0.0, z0], [x0, h, z0], [x1, h, z0], [x1, 0.0, z0]],
            [0.0, 0.0, -1.0],
            [[u0, v1], [u0, v0], [u1, v0], [u1, v1]],
            [0.78, 0.78, 0.78, 1.0],
        );
        append_quad(
            &mut mesh.textured,
            [[x0, 0.0, z0], [x1, 0.0, z0], [x1, 0.0, z1], [x0, 0.0, z1]],
            [0.0, -1.0, 0.0],
            [[u0, v1]; 4],
            TEXTURED_SHADE,
        );
        let x = if col == 0 { x0 } else { x1 };
        let (a, b, normal) = if col == 0 {
            (z1, z0, [-1.0, 0.0, 0.0])
        } else {
            (z0, z1, [1.0, 0.0, 0.0])
        };
        // Use the cabinet's inset edge paint, avoiding the black outline.
        let u = if col == 0 {
            u0 + (u1 - u0) * 0.3125
        } else {
            u1 - (u1 - u0) * 0.3125
        };
        append_quad(
            &mut mesh.textured,
            [[x, 0.0, a], [x, h, a], [x, h, b], [x, 0.0, b]],
            normal,
            [[u, v1], [u, v0], [u, v0], [u, v1]],
            [0.78, 0.78, 0.78, 1.0],
        );
        for row in placement.row..placement.row + 2 {
            claimed[row * geometry.width + column] = true;
        }
    }
}

fn players_house_upright_fixture_placements(
    cells: &[&VisualTile],
    geometry: &GridGeometry,
) -> Vec<TreePlacement> {
    let mut placements = grouped_flat_card_placements(
        cells,
        geometry,
        0x11,
        false,
        crate::players_house::upright_fixture_local,
    );
    for placement in &mut placements {
        placement.remove_all_ground = true;
        placement.card_thickness = geometry.tile_height;
    }
    placements
}

fn players_house_bookcase_placements(
    cells: &[&VisualTile],
    geometry: &GridGeometry,
) -> Vec<TreePlacement> {
    let mut placements = grouped_flat_card_placements(
        cells,
        geometry,
        crate::players_house::FLOOR_TILE,
        false,
        |source| {
            crate::players_house::bookcase_local(source).map(|(column, row)| (column, row, 2, 4))
        },
    );
    for placement in &mut placements {
        placement.card_thickness = geometry.tile_height;
    }
    placements
}

fn players_house_tv_placements(
    cells: &[&VisualTile],
    geometry: &GridGeometry,
) -> Vec<TreePlacement> {
    let mut placements = grouped_flat_card_placements(cells, geometry, 0x01, false, |source| {
        crate::players_house::tv_local(source).map(|(column, row)| (column, row, 2, 2))
    });
    for placement in &mut placements {
        placement.remove_all_ground = true;
        placement.card_thickness = geometry.tile_height;
    }
    placements
}

fn players_house_console_placements(
    cells: &[&VisualTile],
    geometry: &GridGeometry,
) -> Vec<TreePlacement> {
    let mut placements = grouped_flat_card_placements(cells, geometry, 0x01, false, |source| {
        crate::players_house::console_local(source).map(|(column, row)| (column, row, 2, 2))
    });
    for placement in &mut placements {
        placement.card_thickness = geometry.tile_height;
    }
    placements
}

fn players_house_bed_placements(
    cells: &[&VisualTile],
    geometry: &GridGeometry,
) -> Vec<TreePlacement> {
    grouped_flat_card_placements(cells, geometry, 0x01, false, |source| {
        crate::players_house::bed_local(source).map(|(column, row)| (column, row, 2, 4))
    })
}

fn traditional_house_radio_placements(
    cells: &[&VisualTile],
    geometry: &GridGeometry,
) -> Vec<TreePlacement> {
    let mut placements = grouped_flat_card_placements(
        cells,
        geometry,
        crate::house::TRADITIONAL_HOUSE_FLOOR_TILE,
        false,
        |source| {
            crate::house::traditional_radio_local(source).map(|(column, row)| (column, row, 2, 2))
        },
    );
    for placement in &mut placements {
        placement.card_thickness = geometry.tile_height * 0.125;
    }
    placements
}

pub(crate) fn traditional_tatami_floor_source(map: &str, source: &VisualTileSource) -> bool {
    traditional_room::tatami_source(map, source)
}

fn traditional_house_cushion_placements(
    map: &str,
    cells: &[&VisualTile],
    geometry: &GridGeometry,
) -> Vec<TreePlacement> {
    // Native block 04 is continuous FLOOR in the reviewed traditional rooms. Keep this
    // explicit even if a future scene happens to supply flat source 50.
    if traditional_room::floor_map(map) || map == "MountMoonGiftShop" {
        return Vec::new();
    }
    grouped_flat_card_placements(
        cells,
        geometry,
        crate::house::TRADITIONAL_HOUSE_FLOOR_TILE,
        false,
        |source| {
            crate::house::traditional_cushion_local(source).map(|(column, row)| (column, row, 2, 2))
        },
    )
}

fn soul_house_bench_placements(
    cells: &[&VisualTile],
    geometry: &GridGeometry,
) -> Vec<TreePlacement> {
    grouped_flat_card_placements(
        cells,
        geometry,
        crate::house::HOUSE_FLOOR_TILE,
        false,
        |source| {
            crate::house::soul_house_bench_local(source).map(|(column, row)| (column, row, 2, 2))
        },
    )
}

fn house_open_book_placements(
    cells: &[&VisualTile],
    geometry: &GridGeometry,
) -> Vec<TreePlacement> {
    grouped_flat_card_placements(
        cells,
        geometry,
        crate::house::HOUSE_FLOOR_TILE,
        false,
        |source| crate::house::open_book_local(source).map(|(column, row)| (column, row, 2, 2)),
    )
}

fn house_stair_local(
    map_id: &str,
    source: &VisualTileSource,
) -> Option<(u8, u8, crate::players_house::StairKind)> {
    crate::interior::facility_stair_local(map_id, source)
        .or_else(|| crate::house::wise_trios_stair_local(map_id, source))
        .or_else(|| crate::players_house::stair_local(source))
        .or_else(|| crate::house::stair_local(source))
        .or_else(|| crate::interior::player_room_stair_local(source))
}

fn append_house_stairs(
    mesh: &mut TerrainMeshData,
    map_id: &str,
    cells: &[&VisualTile],
    geometry: &GridGeometry,
    claimed: &mut [bool],
) {
    for row in 0..geometry.height.saturating_sub(1) {
        for column in 0..geometry.width.saturating_sub(1) {
            let kind = house_stair_local(map_id, &cells[row * geometry.width + column].source)
                .and_then(|(local_column, local_row, kind)| {
                    (local_column == 0 && local_row == 0).then_some(kind)
                });
            let Some(kind) = kind else {
                continue;
            };
            let complete = (0..2).all(|local_row| {
                (0..2).all(|local_column| {
                    house_stair_local(
                        map_id,
                        &cells[(row + local_row) * geometry.width + column + local_column].source,
                    ) == Some((local_column as u8, local_row as u8, kind))
                })
            });
            if !complete {
                continue;
            }
            // This facility flight is an above-floor stair, not a sunken
            // stairwell. Preserve the authored checker floor beneath its
            // four cells so perspective cannot expose a black rectangular
            // hole between/behind the rising treads.
            if map_id == "TrainerHouseB1F" {
                if let Some(ground_index) = cells.iter().position(|tile| {
                    tile.source.tileset_id.as_ref() == "facility" && tile.source.tile_index == 0x26
                }) {
                    let ground_uv =
                        geometry.uv(ground_index % geometry.width, ground_index / geometry.width);
                    for local_row in 0..2 {
                        for local_column in 0..2 {
                            let (x0, x1, z0, z1) =
                                geometry.bounds(column + local_column, row + local_row);
                            append_top(&mut mesh.textured, [x0, x1, z0, z1], 0.0, ground_uv);
                        }
                    }
                }
            }
            let step_count = 8;
            let strips_per_tile = step_count / 2;
            let step_width = geometry.tile_width * 2.0 / step_count as f32;
            let z0 = geometry.origin_z + row as f32 * geometry.tile_height;
            for step in 0..step_count {
                let source_column = column + step / strips_per_tile;
                let source_strip = step % strips_per_tile;
                let x0 = geometry.origin_x
                    + column as f32 * geometry.tile_width
                    + step as f32 * step_width;
                let x1 = x0 + step_width;
                let height = match kind {
                    crate::players_house::StairKind::UpEast => {
                        (step + 1) as f32 * geometry.tile_height * 2.0 / step_count as f32
                    }
                    crate::players_house::StairKind::DownWest => {
                        (step as f32 - (step_count - 1) as f32) * geometry.tile_height * 2.0
                            / step_count as f32
                    }
                };
                for local_row in 0..2 {
                    let source_row = row + local_row;
                    let tile_z0 = z0 + local_row as f32 * geometry.tile_height;
                    let tile_z1 = tile_z0 + geometry.tile_height;
                    let (u0, u1, v0, v1) = geometry.uv(source_column, source_row);
                    let strip_u0 = u0 + (u1 - u0) * source_strip as f32 / strips_per_tile as f32;
                    let strip_u1 =
                        u0 + (u1 - u0) * (source_strip + 1) as f32 / strips_per_tile as f32;
                    let art_y = (step_count - 1 - step) as f32 * 2.0;
                    let (_, _, art_v0, art_v1) =
                        geometry.uv(source_column, row + (art_y as usize / 8));
                    let tread_v = art_v0 + (art_v1 - art_v0) * ((art_y % 8.0) + 0.5) / 8.0;
                    let step_uv = (strip_u0, strip_u1, tread_v, tread_v);
                    append_top(
                        &mut mesh.textured,
                        [x0, x1, tile_z0, tile_z1],
                        height,
                        step_uv,
                    );
                    let rise = geometry.tile_height * 2.0 / step_count as f32;
                    let base = match kind {
                        crate::players_house::StairKind::UpEast => 0.0,
                        crate::players_house::StairKind::DownWest => {
                            -((step_count - 1) as f32) * rise
                        }
                    };
                    let previous_height = if step == 0 { base } else { height - rise };
                    let shade = [0.78, 0.78, 0.78, 1.0];
                    let paint_u = (strip_u0 + strip_u1) * 0.5;
                    let paint_v = v0 + (v1 - v0) * 0.375;
                    let paint = [[paint_u, paint_v]; 4];
                    if height > previous_height {
                        append_quad(
                            &mut mesh.textured,
                            [
                                [x0, previous_height, tile_z1],
                                [x0, height, tile_z1],
                                [x0, height, tile_z0],
                                [x0, previous_height, tile_z0],
                            ],
                            [-1.0, 0.0, 0.0],
                            paint,
                            shade,
                        );
                    }
                    if height > base {
                        for band in 0..2 {
                            let lower = base + band as f32 * geometry.tile_height;
                            let upper = height.min(lower + geometry.tile_height);
                            if upper <= lower {
                                continue;
                            }
                            let (_, _, sv0, sv1) = geometry.uv(source_column, row + 1 - band);
                            let top_v = sv1 - (sv1 - sv0) * (upper - lower) / geometry.tile_height;
                            if local_row == 0 {
                                append_quad(
                                    &mut mesh.textured,
                                    [
                                        [x0, lower, tile_z0],
                                        [x0, upper, tile_z0],
                                        [x1, upper, tile_z0],
                                        [x1, lower, tile_z0],
                                    ],
                                    [0.0, 0.0, -1.0],
                                    [
                                        [strip_u0, sv1],
                                        [strip_u0, top_v],
                                        [strip_u1, top_v],
                                        [strip_u1, sv1],
                                    ],
                                    shade,
                                );
                            } else {
                                append_quad(
                                    &mut mesh.textured,
                                    [
                                        [x1, lower, tile_z1],
                                        [x1, upper, tile_z1],
                                        [x0, upper, tile_z1],
                                        [x0, lower, tile_z1],
                                    ],
                                    [0.0, 0.0, 1.0],
                                    [
                                        [strip_u1, sv1],
                                        [strip_u1, top_v],
                                        [strip_u0, top_v],
                                        [strip_u0, sv1],
                                    ],
                                    TEXTURED_SHADE,
                                );
                            }
                        }
                        if step == step_count - 1 {
                            append_quad(
                                &mut mesh.textured,
                                [
                                    [x1, base, tile_z0],
                                    [x1, height, tile_z0],
                                    [x1, height, tile_z1],
                                    [x1, base, tile_z1],
                                ],
                                [1.0, 0.0, 0.0],
                                paint,
                                shade,
                            );
                        }
                        append_quad(
                            &mut mesh.textured,
                            [
                                [x0, base, tile_z0],
                                [x1, base, tile_z0],
                                [x1, base, tile_z1],
                                [x0, base, tile_z1],
                            ],
                            [0.0, -1.0, 0.0],
                            paint,
                            shade,
                        );
                    }
                }
            }
            for local_row in 0..2 {
                for local_column in 0..2 {
                    claimed[(row + local_row) * geometry.width + column + local_column] = true;
                }
            }
        }
    }
}

fn house_furniture_placements(
    cells: &[&VisualTile],
    geometry: &GridGeometry,
) -> Vec<HouseFurniturePlacement> {
    let mut placements = Vec::new();
    for (index, tile) in cells.iter().enumerate() {
        let Some((0, 0, kind @ crate::house::FurnitureKind::Stool)) =
            crate::house::furniture_local(&tile.source)
        else {
            continue;
        };
        let column = index % geometry.width;
        let row = index / geometry.width;
        if column + 1 >= geometry.width || row + 1 >= geometry.height {
            continue;
        }
        let complete = (0..2).all(|local_row| {
            (0..2).all(|local_column| {
                let candidate = cells[(row + local_row) * geometry.width + column + local_column];
                crate::house::furniture_local(&candidate.source)
                    == Some((local_column as u8, local_row as u8, kind))
            })
        });
        if complete {
            placements.push(HouseFurniturePlacement { column, row, kind });
        }
    }
    placements.sort_by_key(|placement| (placement.row, placement.column));
    placements
}

fn house_table_placements(
    cells: &[&VisualTile],
    geometry: &GridGeometry,
) -> Vec<HouseTablePlacement> {
    // House1.blk places the dining table across four metatiles. Match the
    // complete source identity rather than only its repeated tile indices:
    // the south outside corners are the authored `$05/$15` perspective
    // pieces, not the `$36/$39` middle-body tiles used by an atlas-only
    // reconstruction of the drawing.
    const HOUSE_DRAWING: [[(u16, u8, u8, u16); 4]; 4] = [
        [
            (0x01, 2, 2, 0x26),
            (0x01, 3, 2, 0x27),
            (0x02, 0, 2, 0x27),
            (0x02, 1, 2, 0x29),
        ],
        [
            (0x01, 2, 3, 0x36),
            (0x01, 3, 3, 0x2f),
            (0x02, 0, 3, 0x2f),
            (0x02, 1, 3, 0x39),
        ],
        [
            (0x0c, 2, 0, 0x05),
            (0x0c, 3, 0, 0x2f),
            (0x0d, 0, 0, 0x2f),
            (0x0d, 1, 0, 0x15),
        ],
        [
            (0x0c, 2, 1, 0x3c),
            (0x0c, 3, 1, 0x3a),
            (0x0d, 0, 1, 0x3a),
            (0x0d, 1, 1, 0x3b),
        ],
    ];
    const PLAYER_FAMILY_DRAWING: [[u16; 4]; 4] = [
        [0x23, 0x22, 0x22, 0x24],
        [0x25, 0x15, 0x15, 0x35],
        [0x25, 0x15, 0x15, 0x35],
        [0x33, 0x32, 0x32, 0x34],
    ];
    let mut placements = Vec::new();
    for row in 0..geometry.height.saturating_sub(3) {
        for column in 0..geometry.width.saturating_sub(3) {
            if (0..4).all(|local_row| {
                (0..4).all(|local_column| {
                    let tile = cells[(row + local_row) * geometry.width + column + local_column];
                    match tile.source.tileset_id.as_ref() {
                        "house" => {
                            let (metatile, subtile_column, subtile_row, tile_index) =
                                HOUSE_DRAWING[local_row][local_column];
                            tile.source.metatile_id == metatile
                                && tile.source.subtile_column == subtile_column
                                && tile.source.subtile_row == subtile_row
                                && tile.source.tile_index == tile_index
                        }
                        "players_house" => {
                            tile.source.tile_index == PLAYER_FAMILY_DRAWING[local_row][local_column]
                        }
                        _ => false,
                    }
                })
            }) {
                placements.push(HouseTablePlacement {
                    column,
                    row,
                    ground_tile_index: crate::house::HOUSE_FLOOR_TILE,
                    height_pixels: crate::house::FurnitureKind::Table.height(),
                });
            }
        }
    }
    const TRADITIONAL_DRAWING: [[u16; 4]; 4] = [
        [0x23, 0x22, 0x22, 0x24],
        [0x42, 0x15, 0x15, 0x43],
        [0x42, 0x15, 0x15, 0x43],
        [0x33, 0x32, 0x32, 0x34],
    ];
    for row in 0..geometry.height.saturating_sub(3) {
        for column in 0..geometry.width.saturating_sub(3) {
            if (0..4).all(|local_row| {
                (0..4).all(|local_column| {
                    let tile = cells[(row + local_row) * geometry.width + column + local_column];
                    tile.source.tileset_id.as_ref() == "traditional_house"
                        && tile.source.tile_index == TRADITIONAL_DRAWING[local_row][local_column]
                })
            }) {
                placements.push(HouseTablePlacement {
                    column,
                    row,
                    ground_tile_index: crate::house::TRADITIONAL_HOUSE_FLOOR_TILE,
                    height_pixels: 4.0,
                });
            }
        }
    }
    placements
}

fn mart_display_rack_placements(
    map_id: &str,
    cells: &[&VisualTile],
    geometry: &GridGeometry,
) -> Vec<TreePlacement> {
    let mut placements = grouped_flat_card_placements(
        cells,
        geometry,
        crate::mart::ground_tile_for_map(map_id),
        false,
        |source| crate::mart::display_rack_local(source).map(|(column, row)| (column, row, 2, 4)),
    );
    for placement in &mut placements {
        placement.remove_all_ground = true;
    }
    placements
}

fn pokecenter_pc_placements(
    map_id: &str,
    cells: &[&VisualTile],
    geometry: &GridGeometry,
) -> Vec<TreePlacement> {
    grouped_flat_card_placements(
        cells,
        geometry,
        crate::pokecenter::FLOOR_TILE,
        true,
        |source| {
            crate::pokecenter::pc_local(map_id, source).map(|(column, row)| (column, row, 2, 2))
        },
    )
}

fn pokecenter_healing_console_placements(
    map_id: &str,
    cells: &[&VisualTile],
    geometry: &GridGeometry,
) -> Vec<TreePlacement> {
    grouped_flat_card_placements(
        cells,
        geometry,
        crate::pokecenter::FLOOR_TILE,
        true,
        |source| {
            crate::pokecenter::healing_console_local(map_id, source)
                .map(|(column, row)| (column, row, 2, 2))
        },
    )
}

fn pokecenter_link_floor_seat_placements(
    map_id: &str,
    cells: &[&VisualTile],
    geometry: &GridGeometry,
) -> Vec<TreePlacement> {
    grouped_flat_card_placements(
        cells,
        geometry,
        crate::pokecenter::FLOOR_TILE,
        false,
        |source| {
            crate::pokecenter::link_floor_seat_local(map_id, source)
                .map(|(column, row)| (column, row, 2, 2))
        },
    )
}

fn append_cafe_table_pedestals(
    mesh: &mut SurfaceMeshData,
    cells: &[&VisualTile],
    geometry: &GridGeometry,
    map_id: &str,
) {
    if map_id == "CeladonCafe" {
        return;
    }
    for tile in cells {
        let source = &tile.source;
        if source.subtile_column != 0
            || source.subtile_row != 0
            || !crate::cafe::is_table(map_id, source)
        {
            continue;
        }
        let column = tile.column as usize;
        let row = tile.row as usize;
        if column + 4 > geometry.width || row + 4 > geometry.height {
            continue;
        }
        let x0 = geometry.origin_x + (column as f32 + 1.5) * geometry.tile_width;
        let x1 = geometry.origin_x + (column as f32 + 2.5) * geometry.tile_width;
        let z0 = geometry.origin_z + (row as f32 + 1.5) * geometry.tile_height;
        let z1 = geometry.origin_z + (row as f32 + 2.5) * geometry.tile_height;
        let y1 = crate::cafe::TABLETOP_BOTTOM;
        for (positions, normal, direction) in [
            (
                [[x0, 0.0, z1], [x0, y1, z1], [x0, y1, z0], [x0, 0.0, z0]],
                [-1.0, 0.0, 0.0],
                Direction::West,
            ),
            (
                [[x1, 0.0, z0], [x1, y1, z0], [x1, y1, z1], [x1, 0.0, z1]],
                [1.0, 0.0, 0.0],
                Direction::East,
            ),
            (
                [[x0, 0.0, z0], [x0, y1, z0], [x1, y1, z0], [x1, 0.0, z0]],
                [0.0, 0.0, -1.0],
                Direction::North,
            ),
            (
                [[x1, 0.0, z1], [x1, y1, z1], [x0, y1, z1], [x0, 0.0, z1]],
                [0.0, 0.0, 1.0],
                Direction::South,
            ),
        ] {
            append_solid_quad(
                mesh,
                positions,
                normal,
                solid_color(SolidKind::Prop, direction),
            );
        }
    }
}

fn grouped_flat_card_placements(
    cells: &[&VisualTile],
    geometry: &GridGeometry,
    ground_tile_index: u16,
    outline_mask: bool,
    classify: impl Fn(&VisualTileSource) -> Option<(u8, u8, usize, usize)>,
) -> Vec<TreePlacement> {
    let mut placements = Vec::new();
    let mut seen = std::collections::HashSet::new();
    for tile in cells {
        let Some((local_column, local_row, width, height)) = classify(&tile.source) else {
            continue;
        };
        let origin_column = tile.column as isize - local_column as isize;
        let origin_row = tile.row as isize - local_row as isize;
        if origin_column < 0
            || origin_row < 0
            || origin_column as usize + width > geometry.width
            || origin_row as usize + height > geometry.height
            || !seen.insert((origin_column, origin_row, width, height))
        {
            continue;
        }
        let complete = (0..height).all(|row| {
            (0..width).all(|column| {
                let cell = cells[(origin_row as usize + row) * geometry.width
                    + origin_column as usize
                    + column];
                classify(&cell.source) == Some((column as u8, row as u8, width, height))
            })
        });
        if complete {
            placements.push(TreePlacement {
                column: origin_column as usize,
                row: origin_row as usize,
                width,
                height,
                ground_tile_index,
                ground_metatile_id: None,
                base_height: 0.0,
                rounded: false,
                outline_mask,
                remove_all_ground: false,
                card_thickness: geometry.tile_height / SOURCE_TILE_HEIGHT,
            });
        }
    }
    placements.sort_by_key(|placement| (placement.row, placement.column));
    placements
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
struct BuildingPlacement {
    column: usize,
    row: usize,
    width: usize,
    height: usize,
    roof_rows: usize,
    ground_tile_index: u16,
}

fn building_facade_height_scale(celadon_department_store: bool) -> f32 {
    if celadon_department_store { 2.0 } else { 1.0 }
}

#[derive(Clone, Copy, Debug, PartialEq)]
struct TreePlacement {
    column: usize,
    row: usize,
    width: usize,
    height: usize,
    ground_tile_index: u16,
    ground_metatile_id: Option<u16>,
    base_height: f32,
    rounded: bool,
    outline_mask: bool,
    remove_all_ground: bool,
    /// Shallow depth behind an authored upright drawing. Most cards stay
    /// paper-thin; house appliances opt into a small casing without changing
    /// or stretching their exact live front art.
    card_thickness: f32,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
struct CasinoStoolPlacement {
    column: usize,
    row: usize,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
struct HouseFurniturePlacement {
    column: usize,
    row: usize,
    kind: crate::house::FurnitureKind,
}

#[derive(Clone, Copy, Debug, PartialEq)]
struct HouseTablePlacement {
    column: usize,
    row: usize,
    ground_tile_index: u16,
    height_pixels: f32,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
struct DiagonalCaveCornerPlacement {
    column: usize,
    row: usize,
    corner: crate::cave::DiagonalCorner,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
struct FacilityDividerPlacement {
    column: usize,
    row: usize,
    width: usize,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
struct FacilityVerticalDividerPlacement {
    column: usize,
    row: usize,
    height: usize,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
struct FacilityDividerCapPlacement {
    column: usize,
    row: usize,
    width: usize,
}

fn facility_divider_placements(
    map_id: &str,
    cells: &[&VisualTile],
    geometry: &GridGeometry,
) -> Vec<FacilityDividerPlacement> {
    if !crate::facility_divider::supports_map(map_id) || geometry.height < 2 {
        return Vec::new();
    }
    let is_complete_wall_column = |column: usize, row: usize| {
        let top = cells[row * geometry.width + column];
        let face = cells[(row + 1) * geometry.width + column];
        crate::facility_divider::is_horizontal_top(map_id, &top.source)
            && crate::facility_divider::is_horizontal_face(map_id, &face.source)
            && crate::facility_divider::horizontal_pair(&top.source, &face.source)
    };
    let mut placements = Vec::new();
    for row in 0..geometry.height - 1 {
        let mut column = 0;
        while column < geometry.width {
            if !is_complete_wall_column(column, row) {
                column += 1;
                continue;
            }
            let start = column;
            while column < geometry.width && is_complete_wall_column(column, row) {
                column += 1;
            }
            placements.push(FacilityDividerPlacement {
                column: start,
                row,
                width: column - start,
            });
        }
    }
    placements
}

fn facility_vertical_divider_placements(
    map_id: &str,
    cells: &[&VisualTile],
    geometry: &GridGeometry,
) -> Vec<FacilityVerticalDividerPlacement> {
    if !crate::facility_divider::supports_map(map_id) || geometry.width < 2 {
        return Vec::new();
    }
    let is_complete_wall_row = |column: usize, row: usize| {
        let left = cells[row * geometry.width + column];
        let right = cells[row * geometry.width + column + 1];
        crate::facility_divider::is_vertical_left(map_id, &left.source)
            && crate::facility_divider::is_vertical_right(map_id, &right.source)
    };
    let mut placements = Vec::new();
    for column in 0..geometry.width - 1 {
        let mut row = 0;
        while row < geometry.height {
            if !is_complete_wall_row(column, row) {
                row += 1;
                continue;
            }
            let start = row;
            while row < geometry.height && is_complete_wall_row(column, row) {
                row += 1;
            }
            placements.push(FacilityVerticalDividerPlacement {
                column,
                row: start,
                height: row - start,
            });
        }
    }
    placements
}

fn facility_divider_cap_placements(
    map_id: &str,
    cells: &[&VisualTile],
    geometry: &GridGeometry,
) -> Vec<FacilityDividerCapPlacement> {
    if !crate::facility_divider::supports_map(map_id) || geometry.width < 2 {
        return Vec::new();
    }
    let is_cap_pair = |column: usize, row: usize| {
        let left = cells[row * geometry.width + column];
        let right = cells[row * geometry.width + column + 1];
        left.source.tile_index == 0x40
            && right.source.tile_index == 0x42
            && crate::facility_divider::is_horizontal_top(map_id, &left.source)
            && crate::facility_divider::is_horizontal_top(map_id, &right.source)
            && (row + 1 >= geometry.height
                || !crate::facility_divider::horizontal_pair(
                    &left.source,
                    &cells[(row + 1) * geometry.width + column].source,
                ))
    };
    let mut placements = Vec::new();
    for row in 0..geometry.height {
        let mut column = 0;
        while column + 1 < geometry.width {
            if !is_cap_pair(column, row) {
                column += 1;
                continue;
            }
            let start = column;
            column += 2;
            while column + 1 < geometry.width && is_cap_pair(column, row) {
                column += 2;
            }
            placements.push(FacilityDividerCapPlacement {
                column: start,
                row,
                width: column - start,
            });
        }
    }
    placements
}

fn facility_divider_stripe_uv(
    cells: &[&VisualTile],
    geometry: &GridGeometry,
    column: usize,
    row: usize,
) -> Result<[[f32; 2]; 4], TerrainMeshError> {
    let stripe_index = cells
        .iter()
        .position(|tile| tile.source.tile_index == 0x4d)
        .ok_or(TerrainMeshError::MissingGroundSample {
            column: column as u32,
            row: row as u32,
            tile_index: 0x4d,
        })?;
    let uv = geometry.uv(stripe_index % geometry.width, stripe_index / geometry.width);
    Ok([[uv.0, uv.3], [uv.1, uv.3], [uv.1, uv.2], [uv.0, uv.2]])
}

fn append_facility_divider_network(
    mesh: &mut TerrainMeshData,
    map_id: &str,
    cells: &[&VisualTile],
    geometry: &GridGeometry,
    claimed: &mut [bool],
) -> Result<(), TerrainMeshError> {
    if !crate::facility_divider::supports_map(map_id) {
        return Ok(());
    }
    let mut occupied = vec![false; geometry.width * geometry.height];

    for placement in facility_divider_placements(map_id, cells, geometry) {
        for column in placement.column..placement.column + placement.width {
            occupied[placement.row * geometry.width + column] = true;
            occupied[(placement.row + 1) * geometry.width + column] = true;
        }
    }
    for placement in facility_vertical_divider_placements(map_id, cells, geometry) {
        for row in placement.row..placement.row + placement.height {
            occupied[row * geometry.width + placement.column] = true;
            occupied[row * geometry.width + placement.column + 1] = true;
        }
    }
    for placement in facility_divider_cap_placements(map_id, cells, geometry) {
        for column in placement.column..placement.column + placement.width {
            occupied[placement.row * geometry.width + column] = true;
        }
    }

    // The Trainer House receptionist stands inside a counter, not behind
    // an arena wall. Follow only the occupied component anchored by its
    // unique $21 reception return; the arena uses a separate wall network.
    // This topology survives padded render grids without guessed map rows.
    let mut reception_counter = vec![false; occupied.len()];
    if map_id == "TrainerHouseB1F" {
        let mut pending = occupied
            .iter()
            .enumerate()
            .filter(|(i, owned)| **owned && cells[*i].source.metatile_id == 0x21)
            .map(|(i, _)| i)
            .collect::<Vec<_>>();
        while let Some(i) = pending.pop() {
            if reception_counter[i] {
                continue;
            }
            reception_counter[i] = true;
            let (x, y) = (i % geometry.width, i / geometry.width);
            for neighbor in [
                (x > 0).then(|| i - 1),
                (x + 1 < geometry.width).then(|| i + 1),
                (y > 0).then(|| i - geometry.width),
                (y + 1 < geometry.height).then(|| i + geometry.width),
            ]
            .into_iter()
            .flatten()
            {
                if occupied[neighbor] && !reception_counter[neighbor] {
                    pending.push(neighbor);
                }
            }
        }
    }

    // Complete authored replacements can retire every legacy divider. In
    // that case there is no remaining face requiring the old paint samples.
    if !occupied.iter().any(|cell| *cell) {
        return Ok(());
    }
    let find_tile = |tile_index| {
        cells
            .iter()
            .position(|tile| tile.source.tile_index == tile_index)
            .ok_or(TerrainMeshError::MissingGroundSample {
                column: 0,
                row: 0,
                tile_index,
            })
    };
    let ground = find_tile(crate::facility_divider::FLOOR_TILE)?;
    let brown = find_tile(0x41)?;
    let ground_uv = geometry.uv(ground % geometry.width, ground / geometry.width);
    let brown_uv = geometry.uv(brown % geometry.width, brown / geometry.width);
    let stripe_uv = facility_divider_stripe_uv(cells, geometry, 0, 0)?;
    // WALL_HEIGHT is authored in eight-pixel source cells; production tiles
    // are32 world units. Match the room shell's ceiling at every render scale.
    let ceiling_height =
        crate::facility_divider::WALL_HEIGHT * geometry.tile_height / SOURCE_TILE_HEIGHT;
    for row in 0..geometry.height {
        for column in 0..geometry.width {
            let index = row * geometry.width + column;
            if !occupied[index] {
                continue;
            }
            claimed[index] = true;
            let wall_height = if reception_counter[index] {
                geometry.tile_height
            } else {
                ceiling_height
            };
            let bounds = geometry.bounds(column, row);
            append_top(
                &mut mesh.textured,
                [bounds.0, bounds.1, bounds.2, bounds.3],
                0.0,
                ground_uv,
            );
            let first_wall_vertex = mesh.textured.positions.len();
            let source = &cells[index].source;
            let top_uv = if matches!(source.tile_index, 0x40..=0x42) {
                geometry.uv(column, row)
            } else if matches!(source.tile_index, 0x4c..=0x4e)
                && row > 0
                && occupied[(row - 1) * geometry.width + column]
            {
                geometry.uv(column, row - 1)
            } else {
                brown_uv
            };
            append_top_shaded(
                &mut mesh.textured,
                [bounds.0, bounds.1, bounds.2, bounds.3],
                wall_height,
                top_uv,
                [0.9, 0.9, 0.9, 1.0],
            );

            let north_open = row == 0 || !occupied[(row - 1) * geometry.width + column];
            let south_open =
                row + 1 == geometry.height || !occupied[(row + 1) * geometry.width + column];
            let west_open = column == 0 || !occupied[row * geometry.width + column - 1];
            let east_open =
                column + 1 == geometry.width || !occupied[row * geometry.width + column + 1];
            for band in 0..2 {
                // The sides must meet the existing ceiling-height cap. Using
                // two source-tile heights left the upper half of every face open.
                let y0 = band as f32 * wall_height * 0.5;
                let y1 = (band + 1) as f32 * wall_height * 0.5;
                if north_open {
                    append_quad(
                        &mut mesh.textured,
                        [
                            [bounds.1, y0, bounds.2],
                            [bounds.0, y0, bounds.2],
                            [bounds.0, y1, bounds.2],
                            [bounds.1, y1, bounds.2],
                        ],
                        [0.0, 0.0, -1.0],
                        stripe_uv,
                        [0.72, 0.72, 0.72, 1.0],
                    );
                }
                if south_open {
                    append_quad(
                        &mut mesh.textured,
                        [
                            [bounds.0, y0, bounds.3],
                            [bounds.1, y0, bounds.3],
                            [bounds.1, y1, bounds.3],
                            [bounds.0, y1, bounds.3],
                        ],
                        [0.0, 0.0, 1.0],
                        stripe_uv,
                        TEXTURED_SHADE,
                    );
                }
                if west_open {
                    append_quad(
                        &mut mesh.textured,
                        [
                            [bounds.0, y0, bounds.2],
                            [bounds.0, y0, bounds.3],
                            [bounds.0, y1, bounds.3],
                            [bounds.0, y1, bounds.2],
                        ],
                        [-1.0, 0.0, 0.0],
                        stripe_uv,
                        [0.8, 0.8, 0.8, 1.0],
                    );
                }
                if east_open {
                    append_quad(
                        &mut mesh.textured,
                        [
                            [bounds.1, y0, bounds.3],
                            [bounds.1, y0, bounds.2],
                            [bounds.1, y1, bounds.2],
                            [bounds.1, y1, bounds.3],
                        ],
                        [1.0, 0.0, 0.0],
                        stripe_uv,
                        TEXTURED_SHADE,
                    );
                }
            }
            // Keep the floor opaque while the full-height wall and cap share
            // the existing smooth divider reveal around an occluded player.
            let wall = first_wall_vertex..mesh.textured.positions.len();
            mesh.textured.cutaway_ranges.push(wall.clone());
            mesh.layered_alpha_textured_ranges.push(wall);
        }
    }
    Ok(())
}

#[cfg(test)]
#[path = "mesh/facility_divider_height_tests.rs"]
mod facility_divider_height_tests;

#[cfg(test)]
mod rocket_wall_ownership_tests {
    use super::*;
    #[test]
    fn claimed_native_rocket_walls_do_not_gain_a_second_striped_network() {
        let tiles = (0..10)
            .map(|i| VisualTile {
                column: (i % 5) as u32,
                row: (i / 5) as u32,
                texture: Default::default(),
                animation_frames: None,
                priority: false,
                source: VisualTileSource {
                    tileset_id: "underground".into(),
                    metatile_id: 9,
                    subtile_column: (i % 5 % 4) as u8,
                    subtile_row: (i / 5) as u8,
                    tile_index: if i % 5 == 4 {
                        0x10
                    } else if i < 5 {
                        4
                    } else {
                        0x14
                    },
                },
            })
            .collect::<Vec<_>>();
        let cells = tiles.iter().collect::<Vec<_>>();
        let g = GridGeometry {
            width: 5,
            height: 2,
            tile_width: 8.,
            tile_height: 8.,
            origin_x: 0.,
            origin_z: 0.,
        };
        let mut baseline = TerrainMeshData::default();
        append_rocket_base_wall_network(
            &mut baseline,
            "TeamRocketBaseB1F",
            &cells,
            &g,
            &mut vec![false; 10],
        );
        assert!(
            !baseline.textured.positions.is_empty(),
            "unclaimed fallback still renders"
        );
        let mut native = TerrainMeshData {
            footing_heights: vec![72.; 10],
            ..Default::default()
        };
        let mut claimed = (0..10).map(|i| i % 5 != 4).collect::<Vec<_>>();
        append_rocket_base_wall_network(&mut native, "TeamRocketBaseB1F", &cells, &g, &mut claimed);
        assert!(
            native.textured.positions.is_empty(),
            "native ownership must suppress every old stripe/cap"
        );
        assert_eq!(native.footing_heights, vec![72.; 10]);
    }
}

fn append_rocket_base_wall_network(
    mesh: &mut TerrainMeshData,
    map_id: &str,
    cells: &[&VisualTile],
    geometry: &GridGeometry,
    claimed: &mut [bool],
) {
    let wall_source: Vec<_> = cells
        .iter()
        .map(|tile| crate::rocket_base::is_wall_cell(map_id, &tile.source))
        .collect();
    let occupied = wall_source
        .iter()
        .enumerate()
        .map(|(i, &wall)| wall && !claimed[i])
        .collect::<Vec<_>>();
    let closes_edge: Vec<_> = cells
        .iter()
        .zip(&wall_source)
        .map(|(tile, occupied)| {
            *occupied || crate::rocket_base::closes_wall_edge(map_id, &tile.source)
        })
        .collect();
    if !occupied.iter().any(|occupied| *occupied) {
        return;
    }
    let find_tile = |tile_index| {
        cells
            .iter()
            .position(|tile| tile.source.tile_index == tile_index)
    };
    let (Some(floor), Some(upper), Some(lower)) = (
        find_tile(crate::rocket_base::FLOOR_TILE),
        find_tile(0x04),
        find_tile(0x14),
    ) else {
        // A clipped frame without the complete authored wall vocabulary is
        // insufficient evidence to fold it. Preserve the faithful flat map.
        return;
    };
    let floor_uv = geometry.uv(floor % geometry.width, floor / geometry.width);
    let default_upper_uv = geometry.uv(upper % geometry.width, upper / geometry.width);
    let default_lower_uv = geometry.uv(lower % geometry.width, lower / geometry.width);
    let face_uv = |(u0, u1, v0, v1)| [[u0, v1], [u1, v1], [u1, v0], [u0, v0]];
    let wall_height = crate::rocket_base::WALL_HEIGHT;

    for row in 0..geometry.height {
        for column in 0..geometry.width {
            let index = row * geometry.width + column;
            if !occupied[index] {
                continue;
            }
            claimed[index] = true;
            let bounds = geometry.bounds(column, row);
            append_top(
                &mut mesh.textured,
                [bounds.0, bounds.1, bounds.2, bounds.3],
                0.0,
                floor_uv,
            );
            let source = &cells[index].source;
            let source_uv = geometry.uv(column, row);
            let top_uv = if crate::rocket_base::is_upper_face(source) {
                source_uv
            } else {
                default_upper_uv
            };
            append_top_shaded(
                &mut mesh.textured,
                [bounds.0, bounds.1, bounds.2, bounds.3],
                wall_height,
                top_uv,
                [0.88, 0.88, 0.88, 1.0],
            );

            let north_open = row == 0 || !closes_edge[(row - 1) * geometry.width + column];
            let south_open =
                row + 1 == geometry.height || !closes_edge[(row + 1) * geometry.width + column];
            let west_open = column == 0 || !closes_edge[row * geometry.width + column - 1];
            let east_open =
                column + 1 == geometry.width || !closes_edge[row * geometry.width + column + 1];
            for band in 0..2 {
                let y0 = band as f32 * wall_height * 0.5;
                let y1 = (band + 1) as f32 * wall_height * 0.5;
                let horizontal_uv = if band == 0 {
                    if crate::rocket_base::is_lower_face(source) {
                        source_uv
                    } else {
                        default_lower_uv
                    }
                } else if crate::rocket_base::is_upper_face(source) {
                    source_uv
                } else {
                    default_upper_uv
                };
                let vertical_uv = if matches!(source.tile_index, 0x0c | 0x0d) {
                    source_uv
                } else {
                    horizontal_uv
                };
                let horizontal_uv = face_uv(horizontal_uv);
                let vertical_uv = face_uv(vertical_uv);
                if north_open {
                    append_quad(
                        &mut mesh.textured,
                        [
                            [bounds.1, y0, bounds.2],
                            [bounds.0, y0, bounds.2],
                            [bounds.0, y1, bounds.2],
                            [bounds.1, y1, bounds.2],
                        ],
                        [0.0, 0.0, -1.0],
                        horizontal_uv,
                        [0.72, 0.72, 0.72, 1.0],
                    );
                }
                if south_open {
                    append_quad(
                        &mut mesh.textured,
                        [
                            [bounds.0, y0, bounds.3],
                            [bounds.1, y0, bounds.3],
                            [bounds.1, y1, bounds.3],
                            [bounds.0, y1, bounds.3],
                        ],
                        [0.0, 0.0, 1.0],
                        horizontal_uv,
                        TEXTURED_SHADE,
                    );
                }
                if west_open {
                    append_quad(
                        &mut mesh.textured,
                        [
                            [bounds.0, y0, bounds.2],
                            [bounds.0, y0, bounds.3],
                            [bounds.0, y1, bounds.3],
                            [bounds.0, y1, bounds.2],
                        ],
                        [-1.0, 0.0, 0.0],
                        vertical_uv,
                        [0.8, 0.8, 0.8, 1.0],
                    );
                }
                if east_open {
                    append_quad(
                        &mut mesh.textured,
                        [
                            [bounds.1, y0, bounds.3],
                            [bounds.1, y0, bounds.2],
                            [bounds.1, y1, bounds.2],
                            [bounds.1, y1, bounds.3],
                        ],
                        [1.0, 0.0, 0.0],
                        vertical_uv,
                        TEXTURED_SHADE,
                    );
                }
            }
        }
    }
}

pub fn audit_cell_coverage(
    tiles: &[VisualTile],
    width: usize,
    height: usize,
) -> Result<Vec<CellCoverageKind>, TerrainMeshError> {
    audit_cell_coverage_on_map("", tiles, width, height)
}

pub fn audit_cell_coverage_on_map(
    map_id: &str,
    tiles: &[VisualTile],
    width: usize,
    height: usize,
) -> Result<Vec<CellCoverageKind>, TerrainMeshError> {
    let cell_count = width
        .checked_mul(height)
        .ok_or(TerrainMeshError::GridTooLarge)?;
    if tiles.len() != cell_count {
        let index = tiles.len().min(cell_count.saturating_sub(1));
        return Err(TerrainMeshError::MissingTile {
            column: (index % width.max(1)) as u32,
            row: (index / width.max(1)) as u32,
        });
    }
    let mut ordered = vec![None; cell_count];
    for tile in tiles {
        let column = usize::try_from(tile.column).map_err(|_| TerrainMeshError::GridTooLarge)?;
        let row = usize::try_from(tile.row).map_err(|_| TerrainMeshError::GridTooLarge)?;
        if column >= width || row >= height {
            return Err(TerrainMeshError::MissingTile {
                column: tile.column,
                row: tile.row,
            });
        }
        let index = row * width + column;
        if ordered[index].replace(tile).is_some() {
            return Err(TerrainMeshError::DuplicateTile {
                column: tile.column,
                row: tile.row,
            });
        }
    }
    let cells: Vec<_> = ordered
        .into_iter()
        .enumerate()
        .map(|(index, tile)| {
            tile.ok_or(TerrainMeshError::MissingTile {
                column: (index % width.max(1)) as u32,
                row: (index / width.max(1)) as u32,
            })
        })
        .collect::<Result<_, _>>()?;
    let geometry = GridGeometry {
        width,
        height,
        tile_width: SOURCE_TILE_HEIGHT,
        tile_height: SOURCE_TILE_HEIGHT,
        origin_x: 0.0,
        origin_z: 0.0,
    };
    let mut audit_shapes: Vec<_> = cells
        .iter()
        .map(|tile| shape_for_source_on_map(map_id, &tile.source))
        .collect();
    resolve_rock_platform_tiers(&cells, &mut audit_shapes, width);
    let mut coverage: Vec<_> = audit_shapes
        .into_iter()
        .map(|shape| match shape {
            CellShape::Flat => CellCoverageKind::Flat,
            CellShape::Water => CellCoverageKind::Water,
            CellShape::PlaneAt { .. } => CellCoverageKind::Plane,
            CellShape::Waterfall => CellCoverageKind::Waterfall,
            CellShape::Cutout { .. } => CellCoverageKind::Cutout,
            CellShape::Relief { .. } | CellShape::FloatingRelief { .. } => CellCoverageKind::Relief,
            CellShape::ShoreBand => CellCoverageKind::Shore,
            CellShape::RaisedTop { .. } => CellCoverageKind::Raised,
            CellShape::RampNorth { .. } | CellShape::RampEast { .. } => CellCoverageKind::Ramp,
            CellShape::FacadeBand {
                solid: SolidKind::Tree,
                ..
            } => CellCoverageKind::Tree,
            CellShape::FacadeBand { .. } => CellCoverageKind::Facade,
            CellShape::LedgeBand { .. } => CellCoverageKind::Ledge,
        })
        .collect();
    for (index, tile) in cells.iter().enumerate() {
        if house_stair_local(map_id, &tile.source).is_some() {
            coverage[index] = CellCoverageKind::Ramp;
        }
    }
    for (index, tile) in cells.iter().enumerate() {
        if crate::rocket_base::is_wall_cell(map_id, &tile.source) {
            coverage[index] = CellCoverageKind::Raised;
        }
    }
    for (column, row, course_width) in players_house::course_origins(&cells, &geometry)
        .into_iter()
        .chain(ordinary_house::course_origins(&cells, &geometry))
    {
        for local_row in 0..4 {
            for local_column in 0..course_width {
                let index = (row + local_row) * width + column + local_column;
                if house_stair_local(map_id, &cells[index].source).is_none() {
                    coverage[index] = CellCoverageKind::Facade;
                }
            }
        }
    }
    for (column, row, course_width, _) in traditional_house::course_origins(&cells, &geometry) {
        for local_row in 0..4 {
            for local_column in 0..course_width {
                coverage[(row + local_row) * width + column + local_column] =
                    CellCoverageKind::Facade;
            }
        }
    }
    for placement in outdoor_building_placements(&cells, &geometry) {
        for row in placement.row..placement.row + placement.height {
            for column in placement.column..placement.column + placement.width {
                coverage[row * width + column] = CellCoverageKind::Building;
            }
        }
    }
    minnesota_architecture::audit(map_id, &cells, &geometry, &mut coverage);
    for placement in complete_tree_placements(&cells, &geometry) {
        for row in placement.row..placement.row + placement.height {
            for column in placement.column..placement.column + placement.width {
                coverage[row * width + column] = CellCoverageKind::Tree;
            }
        }
    }
    let tree_cards = if map_id == "CeladonGym" {
        celadon_hedge_placements(&cells, &geometry)
    } else {
        Vec::new()
    };
    apply_grouped_card_coverage(&mut coverage, width, tree_cards, CellCoverageKind::Tree);
    apply_grouped_card_coverage(
        &mut coverage,
        width,
        cave_small_rock_placements(&cells, &geometry),
        CellCoverageKind::Cutout,
    );
    for placement in diagonal_cave_corner_placements(&cells, &geometry) {
        for row in placement.row..placement.row + 2 {
            for column in placement.column..placement.column + 2 {
                coverage[row * width + column] = CellCoverageKind::Ledge;
            }
        }
    }

    let mut prop_cards = match map_id {
        "AzaleaGym" | "GoldenrodGym" => elite_four_gym_card_placements(map_id, &cells, &geometry),
        "HallOfFame" => hall_of_fame_console_placements(&cells, &geometry),
        "CeruleanGym" => cerulean_statue_placements(&cells, &geometry),
        "FuchsiaGym" => fuchsia_statue_placements(map_id, &cells, &geometry),
        "CeladonGym" => celadon_statue_placements(map_id, &cells, &geometry),
        "VermilionGym" => vermilion_statue_placements(map_id, &cells, &geometry),
        "ViridianGym" => viridian_statue_placements(map_id, &cells, &geometry),
        "VioletGym" | "MahoganyGym" | "BlackthornGym1F" => {
            violet_gym_card_placements(map_id, &cells, &geometry)
        }
        "OlivineGym" => {
            let mut placements = olivine_gym_boulder_placements(&cells, &geometry);
            placements.extend(olivine_gym_statue_placements(map_id, &cells, &geometry));
            placements
        }
        "SaffronGym" => saffron_gym_planter_placements(&cells, &geometry),
        map_id if crate::elite_four_room::supports_boulder_map(map_id) => {
            elite_four_room_boulder_placements(&cells, &geometry)
        }
        _ => Vec::new(),
    };
    prop_cards.extend(ice_path_boulder_placements(&cells, &geometry));
    prop_cards.extend(ice_path_edge_rock_placements(&cells, &geometry));
    prop_cards.extend(ruins_statue_placements(&cells, &geometry));
    prop_cards.extend(power_plant_plant_placements(map_id, &cells, &geometry));
    prop_cards.extend(rocket_base_plant_placements(map_id, &cells, &geometry));
    prop_cards.extend(mart_display_rack_placements(map_id, &cells, &geometry));
    prop_cards.extend(pokecenter_pc_placements(map_id, &cells, &geometry));
    prop_cards.extend(pokecenter_healing_console_placements(
        map_id, &cells, &geometry,
    ));
    prop_cards.extend(pokecenter_link_floor_seat_placements(
        map_id, &cells, &geometry,
    ));
    prop_cards.extend(pokecom_workstation_placements(map_id, &cells, &geometry));
    prop_cards.extend(pokecom_plant_placements(map_id, &cells, &geometry));
    prop_cards.extend(pokecom_chair_placements(map_id, &cells, &geometry));
    prop_cards.extend(park_bench_placements(&cells, &geometry));
    prop_cards.extend(kanto_round_barrier_placements(&cells, &geometry));
    prop_cards.extend(kanto_shoreline_round_barrier_placements(&cells, &geometry));
    prop_cards.extend(ship_stool_placements(map_id, &cells, &geometry));
    prop_cards.extend(ship_rack_placements(map_id, &cells, &geometry));
    prop_cards.extend(ship_barrel_placements(map_id, &cells, &geometry));
    prop_cards.extend(train_station_seat_placements(map_id, &cells, &geometry));
    prop_cards.extend(train_station_planter_placements(map_id, &cells, &geometry));
    prop_cards.extend(train_station_gate_placements(map_id, &cells, &geometry));
    prop_cards.extend(house_plant_placements(&cells, &geometry));
    prop_cards.extend(house_upright_fixture_placements(&cells, &geometry));
    prop_cards.extend(house_bookcase_placements(&cells, &geometry));
    prop_cards.extend(traditional_gift_shop_shelf_placements(
        map_id, &cells, &geometry,
    ));
    prop_cards.extend(house_open_book_placements(&cells, &geometry));
    prop_cards.extend(players_house_bookcase_placements(&cells, &geometry));
    prop_cards.extend(players_house_upright_fixture_placements(&cells, &geometry));
    prop_cards.extend(players_house_tv_placements(&cells, &geometry));
    prop_cards.extend(players_house_console_placements(&cells, &geometry));
    prop_cards.extend(players_house_bed_placements(&cells, &geometry));
    prop_cards.extend(player_room_fixture_placements(&cells, &geometry));
    prop_cards.extend(player_bed_placements(&cells, &geometry));
    prop_cards.extend(traditional_house_radio_placements(&cells, &geometry));
    prop_cards.extend(traditional_house_cushion_placements(
        map_id, &cells, &geometry,
    ));
    prop_cards.extend(wise_trios_divider_placements(map_id, &cells, &geometry));
    if map_id == "SoulHouse" {
        prop_cards.extend(soul_house_bench_placements(&cells, &geometry));
    }
    apply_grouped_card_coverage(&mut coverage, width, prop_cards, CellCoverageKind::Cutout);
    for placement in mr_pokemon_work_counter_placements(map_id, &cells, &geometry) {
        for row in placement.row..placement.row + placement.height {
            for column in placement.column..placement.column + placement.width {
                coverage[row * width + column] = CellCoverageKind::Raised;
            }
        }
    }
    for placement in house_display_table_placements(&cells, &geometry) {
        for row in placement.row..placement.row + placement.height {
            for column in placement.column..placement.column + placement.width {
                coverage[row * width + column] = CellCoverageKind::Raised;
            }
        }
    }
    for placement in warehouse_crate_placements(map_id, &cells, &geometry) {
        for row in placement.row..placement.row + placement.height {
            for column in placement.column..placement.column + placement.width {
                coverage[row * width + column] = CellCoverageKind::Raised;
            }
        }
    }
    for placement in house_furniture_placements(&cells, &geometry) {
        for row in placement.row..placement.row + 2 {
            for column in placement.column..placement.column + 2 {
                coverage[row * width + column] = CellCoverageKind::Raised;
            }
        }
    }
    for placement in house_table_placements(&cells, &geometry) {
        for row in placement.row..placement.row + 4 {
            for column in placement.column..placement.column + 4 {
                coverage[row * width + column] = CellCoverageKind::Raised;
            }
        }
    }
    if crate::casino::is_game_corner_map(map_id) || crate::cafe::is_cafe_map(map_id) {
        for placement in casino_stool_placements(&cells, &geometry) {
            for row in placement.row..placement.row + 2 {
                for column in placement.column..placement.column + 2 {
                    coverage[row * width + column] = CellCoverageKind::Cutout;
                }
            }
        }
    }
    if crate::casino::is_game_corner_map(map_id) {
        apply_grouped_card_coverage(
            &mut coverage,
            width,
            casino_slot_machine_placements(&cells, &geometry),
            CellCoverageKind::Cutout,
        );
        apply_grouped_card_coverage(
            &mut coverage,
            width,
            casino_terminal_placements(&cells, &geometry),
            CellCoverageKind::Cutout,
        );
        apply_grouped_card_coverage(
            &mut coverage,
            width,
            casino_plant_placements(&cells, &geometry),
            CellCoverageKind::Cutout,
        );
    }
    Ok(coverage)
}

fn apply_grouped_card_coverage(
    coverage: &mut [CellCoverageKind],
    width: usize,
    placements: impl IntoIterator<Item = TreePlacement>,
    kind: CellCoverageKind,
) {
    for placement in placements {
        for row in placement.row..placement.row + placement.height {
            for column in placement.column..placement.column + placement.width {
                coverage[row * width + column] = kind;
            }
        }
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
struct BankColumnRun {
    north: usize,
    front: usize,
}

fn is_goldenrod_game_corner(
    cells: &[&VisualTile],
    geometry: &GridGeometry,
    placement: BuildingPlacement,
) -> bool {
    placement.width == 12
        && placement.height == 8
        && placement.roof_rows == 4
        && cells[placement.row * geometry.width + placement.column]
            .source
            .tileset_id
            .as_ref()
            == "johto_modern"
        && cells[(placement.row + 4) * geometry.width + placement.column + 4]
            .source
            .metatile_id
            == 0x17
}

fn bank_column_runs(shapes: &[CellShape], geometry: &GridGeometry) -> Vec<Option<BankColumnRun>> {
    let mut runs = vec![None; shapes.len()];
    for column in 0..geometry.width {
        let mut row = 0;
        while row < geometry.height {
            let index = row * geometry.width + column;
            let is_bank = !matches!(
                shapes[index],
                CellShape::RampNorth { .. } | CellShape::RampEast { .. }
            ) && shapes[index].solid_kind() == SolidKind::Bank
                && shapes[index].surface_height(geometry.tile_height) > 0.0;
            if !is_bank {
                row += 1;
                continue;
            }
            let north = row;
            let run_height = shapes[index].surface_height(geometry.tile_height);
            while row + 1 < geometry.height {
                let next = (row + 1) * geometry.width + column;
                if shapes[next].solid_kind() != SolidKind::Bank
                    || shapes[next].surface_height(geometry.tile_height) <= 0.0
                    || (shapes[next].surface_height(geometry.tile_height) - run_height).abs()
                        > f32::EPSILON
                {
                    break;
                }
                row += 1;
            }
            let run = BankColumnRun { north, front: row };
            for run_row in north..=row {
                runs[run_row * geometry.width + column] = Some(run);
            }
            row += 1;
        }
    }
    runs
}

fn complete_tree_placements(cells: &[&VisualTile], geometry: &GridGeometry) -> Vec<TreePlacement> {
    let mut placements = Vec::new();
    let mut seen = std::collections::HashSet::new();
    for tile in cells {
        let (local_column, local_row, width, height, ground_tile_index, base_height, rounded) =
            match (tile.source.tileset_id.as_ref(), tile.source.metatile_id) {
                ("johto" | "johto_modern", 0x05) => (
                    tile.source.subtile_column % 2,
                    tile.source.subtile_row,
                    2,
                    4,
                    if tile.source.tileset_id.as_ref() == "johto_modern" {
                        0x06
                    } else {
                        0x05
                    },
                    0.0,
                    true,
                ),
                ("battle_tower_outside", _) => {
                    let Some(group) = battle_tower_tree_group(&tile.source) else {
                        continue;
                    };
                    (
                        group.local_column,
                        group.local_row,
                        group.width,
                        group.height,
                        group.ground_tile_index,
                        0.0,
                        true,
                    )
                }
                ("johto_modern", 0x3d) if tile.source.subtile_row < 2 => (
                    tile.source.subtile_column % 2,
                    tile.source.subtile_row,
                    2,
                    2,
                    0x06,
                    0.0,
                    true,
                ),
                ("johto_modern", 0x2f) if tile.source.subtile_row < 2 => (
                    tile.source.subtile_column % 2,
                    tile.source.subtile_row,
                    2,
                    2,
                    0x05,
                    0.0,
                    true,
                ),
                ("johto", 0x60) if tile.source.subtile_column < 2 => (
                    tile.source.subtile_column,
                    tile.source.subtile_row % 2,
                    2,
                    2,
                    0x05,
                    0.0,
                    true,
                ),
                ("johto", 0x61) => (
                    tile.source.subtile_column % 2,
                    tile.source.subtile_row % 2,
                    2,
                    2,
                    0x05,
                    0.0,
                    true,
                ),
                ("johto", 0x5d) if tile.source.subtile_row < 2 => (
                    tile.source.subtile_column % 2,
                    tile.source.subtile_row,
                    2,
                    2,
                    0x05,
                    0.0,
                    true,
                ),
                ("johto", 0x2a | 0x2c | 0x2d) if tile.source.subtile_row < 2 => (
                    tile.source.subtile_column % 2,
                    tile.source.subtile_row,
                    2,
                    2,
                    0x05,
                    0.0,
                    true,
                ),
                ("johto", 0x62) if tile.source.subtile_column >= 2 => (
                    tile.source.subtile_column - 2,
                    tile.source.subtile_row % 2,
                    2,
                    2,
                    0x05,
                    0.0,
                    true,
                ),
                ("johto", 0x65) if tile.source.subtile_row >= 2 => (
                    tile.source.subtile_column % 2,
                    tile.source.subtile_row - 2,
                    2,
                    2,
                    0x05,
                    0.0,
                    true,
                ),
                ("forest", 0x05) => (
                    tile.source.subtile_column,
                    tile.source.subtile_row,
                    4,
                    4,
                    0x05,
                    0.0,
                    true,
                ),
                ("forest", _) if matches!(tile.source.tile_index, 0x26 | 0x27 | 0x36 | 0x37) => (
                    u8::from(matches!(tile.source.tile_index, 0x27 | 0x37)),
                    u8::from(matches!(tile.source.tile_index, 0x36 | 0x37)),
                    2,
                    2,
                    0x05,
                    0.0,
                    true,
                ),
                ("park", _) => {
                    if let Some((local_column, local_row)) =
                        crate::park::large_tree_local(&tile.source)
                    {
                        (
                            local_column,
                            local_row,
                            4,
                            4,
                            crate::park::PARK_TREE_GROUND_TILE,
                            0.0,
                            true,
                        )
                    } else if let Some((_, local_column, local_row)) =
                        crate::park::hoop_fence_local(&tile.source)
                    {
                        (
                            local_column,
                            local_row,
                            2,
                            2,
                            crate::park::PARK_TREE_GROUND_TILE,
                            0.0,
                            true,
                        )
                    } else {
                        continue;
                    }
                }
                ("kanto", _) if shape_for_source(&tile.source).solid_kind() == SolidKind::Tree => (
                    tile.source.subtile_column % 2,
                    tile.source.subtile_row % 2,
                    2,
                    2,
                    KANTO_GROUND_TILE_INDEX,
                    0.0,
                    true,
                ),
                ("tower", 0x32..=0x36)
                    if matches!(tile.source.tile_index, 0x04 | 0x05 | 0x14 | 0x15) =>
                {
                    (
                        u8::from(matches!(tile.source.tile_index, 0x05 | 0x15)),
                        u8::from(matches!(tile.source.tile_index, 0x14 | 0x15)),
                        2,
                        2,
                        crate::tower::TOWER_FLOOR_TILE,
                        0.0,
                        true,
                    )
                }
                _ => continue,
            };
        let origin_column = tile.column as isize - local_column as isize;
        let origin_row = tile.row as isize - local_row as isize;
        if origin_column < 0
            || origin_row < 0
            || origin_column as usize + width > geometry.width
            || origin_row as usize + height > geometry.height
            || !seen.insert((origin_column, origin_row, width, height))
        {
            continue;
        }
        let complete = (0..height).all(|row| {
            (0..width).all(|column| {
                let cell = cells[(origin_row as usize + row) * geometry.width
                    + origin_column as usize
                    + column];
                if let Some((expected_kind, leading_column, leading_row)) =
                    crate::park::hoop_fence_local(&tile.source)
                {
                    return crate::park::hoop_fence_local(&cell.source).is_some_and(
                        |(kind, x, y)| {
                            kind == expected_kind
                                && x as usize == column
                                && y as usize == row
                                && cell.source.metatile_id == tile.source.metatile_id
                                && cell.source.subtile_column as isize - x as isize
                                    == tile.source.subtile_column as isize - leading_column as isize
                                && cell.source.subtile_row as isize - y as isize
                                    == tile.source.subtile_row as isize - leading_row as isize
                        },
                    );
                }
                cell.source.tileset_id == tile.source.tileset_id
                    && (shape_for_source(&cell.source).solid_kind() == SolidKind::Tree
                        || crate::park::large_tree_local(&cell.source).is_some()
                        || (cell.source.tileset_id.as_ref() == "johto"
                            && cell.source.metatile_id == 0x6a
                            && cell.source.subtile_column < 2)
                        || (cell.source.tileset_id.as_ref() == "johto"
                            && cell.source.metatile_id == 0x6c
                            && cell.source.subtile_column < 2
                            && cell.source.subtile_row < 2))
            })
        });
        if complete {
            placements.push(TreePlacement {
                column: origin_column as usize,
                row: origin_row as usize,
                width,
                height,
                ground_tile_index,
                ground_metatile_id: (tile.source.tileset_id.as_ref() == "park")
                    .then_some(crate::park::PARK_TREE_GROUND_METATILE),
                base_height,
                rounded,
                outline_mask: true,
                remove_all_ground: false,
                card_thickness: 0.0,
            });
        }
    }
    placements.sort_by_key(|placement| (placement.row, placement.column));
    placements
}

fn outdoor_building_placements(
    cells: &[&VisualTile],
    geometry: &GridGeometry,
) -> Vec<BuildingPlacement> {
    let mut metatiles = HashMap::new();
    for tile in cells {
        let model_tileset =
            crate::building_style::native_structure_tileset(tile.source.tileset_id.as_ref());
        if !matches!(
            model_tileset,
            "johto"
                | "johto_modern"
                | "kanto"
                | "forest"
                | "battle_tower_outside"
                | "johto_glacier_rail"
                | "mn_outdoor_johto_stairs"
                | "mn_outdoor_modern_stairs_glacier_rail"
                | "mn_detroit_lakes_glacier_rail"
        ) {
            continue;
        }
        let origin = (
            tile.column as isize - tile.source.subtile_column as isize,
            tile.row as isize - tile.source.subtile_row as isize,
        );
        metatiles
            .entry(origin)
            .or_insert((model_tileset, tile.source.metatile_id));
    }

    let mut placements = Vec::new();
    for (&(origin_x, origin_y), &(tileset_id, metatile_id)) in &metatiles {
        for template in BUILDING_TEMPLATES {
            if template.tileset != tileset_id || template.rows[0][0] != metatile_id {
                continue;
            }
            let matches = template.rows.iter().enumerate().all(|(template_y, row)| {
                row.iter().enumerate().all(|(template_x, expected)| {
                    metatiles
                        .get(&(
                            origin_x + (template_x * 4) as isize,
                            origin_y + (template_y * 4) as isize,
                        ))
                        .is_some_and(|(candidate_tileset, candidate)| {
                            *candidate_tileset == template.tileset && candidate == expected
                        })
                })
            });
            let width = template.rows[0].len() * 4 - template.skip_left_source_columns;
            let height = template.rows.len() * 4 - template.skip_top_source_rows;
            if matches
                && origin_x >= 0
                && origin_y >= 0
                && origin_x as usize + template.skip_left_source_columns + width <= geometry.width
                && origin_y as usize + template.skip_top_source_rows + height <= geometry.height
            {
                placements.push(BuildingPlacement {
                    column: origin_x as usize + template.skip_left_source_columns,
                    row: origin_y as usize + template.skip_top_source_rows,
                    width,
                    height,
                    roof_rows: template.roof_rows,
                    ground_tile_index: template.ground_tile,
                });
                // The catalog is most-specific first. Once a complete drawing
                // matches, do not also stamp a shorter prefix as a second
                // building inside the same landmark.
                break;
            }
        }
    }

    append_kanto_building_placements(&metatiles, geometry, &mut placements);
    for (column, row) in johto_closed_mound_origins(cells, geometry.width, geometry.height) {
        placements.push(BuildingPlacement {
            column,
            row,
            width: 12,
            height: 8,
            roof_rows: 6,
            ground_tile_index: 0x01,
        });
    }
    for (column, row, width) in ice_path_plateau_origins(cells, geometry.width, geometry.height) {
        placements.push(BuildingPlacement {
            column,
            row,
            width,
            height: 8,
            roof_rows: 6,
            ground_tile_index: 0x9a,
        });
    }
    // A facade row can itself resemble a shorter catalog template. Game
    // Corner is the clearest case: its $10/$17/$11 lower row was stamped a
    // second time as a shallow building, producing an L-shaped roof across
    // the front. Give the largest complete drawing ownership first and reject
    // every later placement that overlaps one of its source cells.
    placements.sort_by_key(|placement| {
        (
            std::cmp::Reverse(placement.width * placement.height),
            placement.row,
            placement.column,
        )
    });
    let mut occupied = vec![false; geometry.width * geometry.height];
    placements.retain(|placement| {
        let overlaps = (placement.row..placement.row + placement.height).any(|row| {
            (placement.column..placement.column + placement.width)
                .any(|column| occupied[row * geometry.width + column])
        });
        if overlaps {
            return false;
        }
        for row in placement.row..placement.row + placement.height {
            for column in placement.column..placement.column + placement.width {
                occupied[row * geometry.width + column] = true;
            }
        }
        true
    });
    placements.sort_by_key(|placement| (placement.row, placement.column));
    placements.dedup();
    placements
}

fn johto_closed_mound_origins(
    cells: &[&VisualTile],
    width: usize,
    height: usize,
) -> Vec<(usize, usize)> {
    let mut metatiles = HashMap::new();
    for tile in cells {
        if tile.source.tileset_id.as_ref() != "johto" {
            continue;
        }
        let origin_column = tile.column as isize - tile.source.subtile_column as isize;
        let origin_row = tile.row as isize - tile.source.subtile_row as isize;
        if origin_column >= 0 && origin_row >= 0 {
            metatiles
                .entry((origin_column as usize, origin_row as usize))
                .or_insert(tile.source.metatile_id);
        }
    }
    let expected = [[0x6a, 0x70, 0x6b], [0x6c, 0x72, 0x6d]];
    let mut origins = Vec::new();
    for (&(column, row), &first) in &metatiles {
        if first != expected[0][0] || column + 12 > width || row + 8 > height {
            continue;
        }
        let complete = expected.iter().enumerate().all(|(block_row, ids)| {
            ids.iter().enumerate().all(|(block_column, expected_id)| {
                metatiles.get(&(column + block_column * 4, row + block_row * 4))
                    == Some(expected_id)
            })
        });
        if complete {
            origins.push((column, row));
        }
    }
    origins.sort_unstable();
    origins.dedup();
    origins
}

/// Ice Path's rock islands and mainland shelves use one variable-width,
/// two-block-deep drawing. The north row is `$04 $05... $06`; the south row
/// carries exact front, corner, and opening variants. Six source-tile rows
/// form the cap and the final two form its front, matching the existing mound
/// primitive without classifying any block in isolation.
fn ice_path_plateau_origins(
    cells: &[&VisualTile],
    width: usize,
    height: usize,
) -> Vec<(usize, usize, usize)> {
    let mut metatiles = HashMap::new();
    for tile in cells {
        if tile.source.tileset_id.as_ref() != "ice_path" {
            continue;
        }
        let origin_column = tile.column as isize - tile.source.subtile_column as isize;
        let origin_row = tile.row as isize - tile.source.subtile_row as isize;
        if origin_column >= 0 && origin_row >= 0 {
            metatiles
                .entry((origin_column as usize, origin_row as usize))
                .or_insert(tile.source.metatile_id);
        }
    }
    let mut origins = Vec::new();
    for (&(column, row), &first) in &metatiles {
        if first != 0x04 || row + 8 > height {
            continue;
        }
        for block_width in 2..=(width.saturating_sub(column) / 4) {
            let last_column = column + (block_width - 1) * 4;
            if metatiles.get(&(last_column, row)) != Some(&0x06)
                || (1..block_width - 1)
                    .any(|block| metatiles.get(&(column + block * 4, row)) != Some(&0x05))
            {
                continue;
            }
            let south: Vec<_> = (0..block_width)
                .filter_map(|block| metatiles.get(&(column + block * 4, row + 4)).copied())
                .collect();
            let complete_south = south.len() == block_width
                && matches!(south.last(), Some(0x0e | 0x3a))
                && matches!(south.first(), Some(0x09 | 0x0c | 0x10))
                && south.iter().all(|id| {
                    matches!(
                        id,
                        0x09 | 0x0c | 0x0d | 0x0e | 0x10 | 0x11 | 0x12 | 0x3a | 0x3e
                    )
                });
            if complete_south {
                origins.push((column, row, block_width * 4));
                break;
            }
        }
    }
    origins.sort_unstable();
    origins.dedup();
    origins
}

fn ice_path_closed_rock_mass_origins(
    cells: &[&VisualTile],
    width: usize,
    height: usize,
) -> Vec<(usize, usize)> {
    let mut origins = Vec::new();
    for tile in cells {
        let Some((local_column, local_row)) = crate::ice_path::rock_mass_local(&tile.source) else {
            continue;
        };
        let origin_column = tile.column as isize - isize::from(local_column);
        let origin_row = tile.row as isize - isize::from(local_row);
        if origin_column < 0
            || origin_row < 0
            || origin_column as usize + 4 > width
            || origin_row as usize + 4 > height
        {
            continue;
        }
        let complete = (0..4).all(|row| {
            (0..4).all(|column| {
                let candidate =
                    cells[(origin_row as usize + row) * width + origin_column as usize + column];
                crate::ice_path::rock_mass_local(&candidate.source)
                    == Some((column as u8, row as u8))
                    && candidate.source.metatile_id == tile.source.metatile_id
            })
        });
        if complete {
            origins.push((origin_column as usize, origin_row as usize));
        }
    }
    origins.sort_unstable();
    origins.dedup();
    origins
}

fn append_ice_path_closed_rock_mass(
    mesh: &mut TerrainMeshData,
    cells: &[&VisualTile],
    geometry: &GridGeometry,
    column: usize,
    row: usize,
    claimed: &mut [bool],
) -> Result<(), TerrainMeshError> {
    const WIDTH: usize = 4;
    const HEIGHT: usize = 4;
    const CAP_ROWS: usize = 2;
    let world_height = 16.0 * geometry.tile_height / SOURCE_TILE_HEIGHT;
    let batter = 0.0;

    let ground_index = cells
        .iter()
        .position(|tile| tile.source.tile_index == crate::ice_path::CAVE_GROUND_TILE)
        .ok_or(TerrainMeshError::MissingGroundSample {
            column: column as u32,
            row: row as u32,
            tile_index: crate::ice_path::CAVE_GROUND_TILE,
        })?;
    let ground_uv = geometry.uv(ground_index % geometry.width, ground_index / geometry.width);
    for local_row in 0..HEIGHT {
        for local_column in 0..WIDTH {
            let index = (row + local_row) * geometry.width + column + local_column;
            claimed[index] = true;
            let (x0, x1, z0, z1) = geometry.bounds(column + local_column, row + local_row);
            append_top(&mut mesh.textured, [x0, x1, z0, z1], 0.0, ground_uv);
        }
    }

    // The northern two source rows are the authored top. Preserve every
    // source cell once on a single level plane; the southern two rows become
    // the front face below rather than remaining duplicated on the floor.
    for local_row in 0..CAP_ROWS {
        for local_column in 0..WIDTH {
            let (x0, x1, z0, z1) = geometry.bounds(column + local_column, row + local_row);
            append_top(
                &mut mesh.textured,
                [x0, x1, z0, z1],
                world_height,
                geometry.uv(column + local_column, row + local_row),
            );
        }
    }

    let first = geometry.bounds(column, row);
    let last = geometry.bounds(column + WIDTH - 1, row + CAP_ROWS - 1);
    let x0 = first.0;
    let x1 = last.1;
    let north_z = first.2;
    let front_z = last.3;
    let face_band_height = world_height / (HEIGHT - CAP_ROWS) as f32;
    for band in 0..HEIGHT - CAP_ROWS {
        let top = world_height - band as f32 * face_band_height;
        let bottom = top - face_band_height;
        let top_batter = batter * (1.0 - top / world_height);
        let bottom_batter = batter * (1.0 - bottom / world_height);
        for local_column in 0..WIDTH {
            let bounds = geometry.bounds(column + local_column, row + CAP_ROWS + band);
            let left_top = bounds.0 - if local_column == 0 { top_batter } else { 0.0 };
            let left_bottom = bounds.0
                - if local_column == 0 {
                    bottom_batter
                } else {
                    0.0
                };
            let right_top = bounds.1
                + if local_column + 1 == WIDTH {
                    top_batter
                } else {
                    0.0
                };
            let right_bottom = bounds.1
                + if local_column + 1 == WIDTH {
                    bottom_batter
                } else {
                    0.0
                };
            let (u0, u1, v0, v1) = geometry.uv(column + local_column, row + CAP_ROWS + band);
            append_quad(
                &mut mesh.textured,
                [
                    [right_bottom, bottom, front_z + bottom_batter],
                    [right_top, top, front_z + top_batter],
                    [left_top, top, front_z + top_batter],
                    [left_bottom, bottom, front_z + bottom_batter],
                ],
                Vec3::new(0.0, batter, world_height).normalize().to_array(),
                [[u1, v1], [u1, v0], [u0, v0], [u0, v1]],
                TEXTURED_SHADE,
            );
        }
    }

    // Implied faces continue the native ice courses around the solid.
    // They must not switch to the generic brown rock palette.
    for band in 0..2 {
        let top = world_height - band as f32 * geometry.tile_height;
        let bottom = top - geometry.tile_height;
        for depth in 0..CAP_ROWS {
            let za = north_z + depth as f32 * geometry.tile_height;
            let zb = za + geometry.tile_height;
            for east in [false, true] {
                let x = if east { x1 } else { x0 };
                let source_col = if east { WIDTH - 1 - depth } else { depth };
                let (u0, u1, v0, v1) = geometry.uv(column + source_col, row + CAP_ROWS + band);
                let (a, b, n) = if east {
                    (za, zb, [1.0, 0.0, 0.0])
                } else {
                    (zb, za, [-1.0, 0.0, 0.0])
                };
                append_quad(
                    &mut mesh.textured,
                    [[x, bottom, a], [x, top, a], [x, top, b], [x, bottom, b]],
                    n,
                    [[u0, v1], [u0, v0], [u1, v0], [u1, v1]],
                    [0.78, 0.78, 0.78, 1.0],
                );
            }
        }
        for col in 0..WIDTH {
            let xa = x0 + col as f32 * geometry.tile_width;
            let xb = xa + geometry.tile_width;
            let (u0, u1, v0, v1) = geometry.uv(column + col, row + CAP_ROWS + band);
            append_quad(
                &mut mesh.textured,
                [
                    [xa, bottom, north_z],
                    [xa, top, north_z],
                    [xb, top, north_z],
                    [xb, bottom, north_z],
                ],
                [0.0, 0.0, -1.0],
                [[u0, v1], [u0, v0], [u1, v0], [u1, v1]],
                [0.68, 0.68, 0.68, 1.0],
            );
        }
    }
    Ok(())
}

fn append_kanto_building_placements(
    metatiles: &HashMap<(isize, isize), (&str, u16)>,
    geometry: &GridGeometry,
    placements: &mut Vec<BuildingPlacement>,
) {
    let at = |x: isize, y: isize| {
        metatiles
            .get(&(x, y))
            .and_then(|(tileset, id)| (*tileset == "kanto").then_some(*id))
    };
    let fits = |x: isize, y: isize, width: usize, height: usize| {
        x >= 0
            && y >= 0
            && x as usize + width * 4 <= geometry.width
            && y as usize + height * 4 <= geometry.height
    };
    let mut add = |x: isize, y: isize, width_blocks: usize, height_blocks: usize, roof_rows| {
        if fits(x, y, width_blocks, height_blocks) {
            placements.push(BuildingPlacement {
                column: x as usize,
                row: y as usize,
                width: width_blocks * 4,
                height: height_blocks * 4,
                roof_rows,
                ground_tile_index: KANTO_GROUND_TILE_INDEX,
            });
        }
    };

    for (&(x, y), &(tileset, first)) in metatiles {
        if tileset != "kanto" {
            continue;
        }

        // Kanto's large buildings use a roof-cap grammar: $20 begins the
        // roof, zero or more $54 spans extend it, and $21 closes it. The
        // next metatile row is the matching facade. This is the same
        // connected-run idea used by the reference renderer, expressed in
        // Crystal's stable metatile identities rather than collision.
        if first == 0x20 {
            for width_blocks in 2..=8 {
                let last_x = x + ((width_blocks - 1) * 4) as isize;
                if at(last_x, y) != Some(0x21)
                    || (1..width_blocks - 1)
                        .any(|column| at(x + (column * 4) as isize, y) != Some(0x54))
                {
                    continue;
                }
                let facade_y = y + 4;
                let facade_start = at(x, facade_y);
                let facade_end = at(last_x, facade_y);
                if matches!(facade_start, Some(0x37 | 0x7c))
                    && matches!(facade_end, Some(0x7e | 0x72 | 0x73))
                    && (1..width_blocks - 1).all(|column| {
                        matches!(
                            at(x + (column * 4) as isize, facade_y),
                            Some(0x3a | 0x7d | 0x7f)
                        )
                    })
                {
                    add(x, y, width_blocks, 2, 4);
                    break;
                }

                // Celadon Department Store combines the ordinary
                // $20/$54*/$21 roof cap with repeated rounded window
                // courses before its $37/$3a*/$73 entrance course.  The
                // rounded-course detector below cannot own the cap above
                // it, which left that roof artwork painted flat behind the
                // tower.  Claim the complete landmark from its real cap and
                // keep only that first metatile row top-facing.
                let rounded_row_matches = |candidate_y: isize| {
                    at(x, candidate_y) == Some(0x68)
                        && at(last_x, candidate_y) == Some(0x69)
                        && (1..width_blocks - 1)
                            .all(|column| at(x + (column * 4) as isize, candidate_y) == Some(0x7f))
                };
                let mut rounded_rows = 0;
                while rounded_row_matches(y + ((rounded_rows + 1) * 4) as isize) {
                    rounded_rows += 1;
                }
                if rounded_rows == 0 {
                    continue;
                }
                let entrance_y = y + ((rounded_rows + 1) * 4) as isize;
                if at(x, entrance_y) == Some(0x37)
                    && matches!(at(last_x, entrance_y), Some(0x73 | 0x7e))
                    && (1..width_blocks - 1).all(|column| {
                        matches!(at(x + (column * 4) as isize, entrance_y), Some(0x3a | 0x7d))
                    })
                {
                    add(x, y, width_blocks, rounded_rows + 2, 4);
                    break;
                }
            }
        }

        // Rounded-cap buildings include both ordinary Centers and tall city
        // landmarks. $68/$7f*/$69 may repeat for several complete storeys;
        // consume the whole vertical run before folding the final facade.
        // This is the reference renderer's longest-template-first rule and
        // prevents Silph Co.'s upper windows from remaining painted flat.
        if first == 0x68 && at(x, y - 4) != Some(0x68) {
            for width_blocks in 2..=5 {
                let last_x = x + ((width_blocks - 1) * 4) as isize;
                if at(last_x, y) != Some(0x69)
                    || (1..width_blocks - 1)
                        .any(|column| at(x + (column * 4) as isize, y) != Some(0x7f))
                {
                    continue;
                }
                let cap_row_matches = |candidate_y: isize| {
                    at(x, candidate_y) == Some(0x68)
                        && at(last_x, candidate_y) == Some(0x69)
                        && (1..width_blocks - 1)
                            .all(|column| at(x + (column * 4) as isize, candidate_y) == Some(0x7f))
                };
                let mut cap_rows = 1;
                while cap_row_matches(y + (cap_rows * 4) as isize) {
                    cap_rows += 1;
                }
                let facade_y = y + (cap_rows * 4) as isize;
                if at(x, facade_y) == Some(0x37)
                    && matches!(at(last_x, facade_y), Some(0x73 | 0x7e))
                    && (1..width_blocks - 1).all(|column| {
                        matches!(
                            at(x + (column * 4) as isize, facade_y),
                            Some(0x3a | 0x7d | 0x53)
                        )
                    })
                {
                    add(x, y, width_blocks, cap_rows + 1, 4);
                    break;
                }
            }
        }

        // A museum is three complete metatile rows. Recognizing only its
        // lower75/71/76 cap leaves a second, flat0c/0d/0e roof behind the hall.
        if first == 0x0c {
            for width_blocks in 2..=5 {
                let last_x = x + ((width_blocks - 1) * 4) as isize;
                if at(last_x, y) == Some(0x0e)
                    && (1..width_blocks - 1).all(|c| at(x + (c * 4) as isize, y) == Some(0x0d))
                    && at(x, y + 4) == Some(0x75)
                    && at(last_x, y + 4) == Some(0x76)
                    && (1..width_blocks - 1).all(|c| at(x + (c * 4) as isize, y + 4) == Some(0x71))
                    && at(x, y + 8) == Some(0x37)
                    && at(last_x, y + 8) == Some(0x7e)
                    && (1..width_blocks - 1).all(|c| at(x + (c * 4) as isize, y + 8) == Some(0x7d))
                {
                    add(x, y, width_blocks, 3, 8);
                    break;
                }
            }
        }

        // Gyms and civic buildings use explicit cap/middle/end courses.
        if first == 0x0c {
            for width_blocks in 2..=6 {
                let last_x = x + ((width_blocks - 1) * 4) as isize;
                if at(last_x, y) == Some(0x0e)
                    && (1..width_blocks - 1)
                        .all(|column| at(x + (column * 4) as isize, y) == Some(0x0d))
                    && at(x, y + 4) == Some(0x10)
                    && at(last_x, y + 4) == Some(0x12)
                    && (1..width_blocks - 1)
                        .all(|column| at(x + (column * 4) as isize, y + 4) == Some(0x11))
                {
                    add(x, y, width_blocks, 2, 4);
                    break;
                }
            }
        }

        // Route 2's Diglett's Cave mound is one 4x2-block drawing. Its first
        // six source-tile rows are the top-down plateau and its final two are
        // the cave mouth/front course. Claim it as one pixel structure so the
        // diagonal shoulder and inset notch come from the drawing's actual
        // silhouette instead of filling the complete metatile rectangle.
        if first == 0x3e
            && at(x + 4, y) == Some(0x3f)
            && at(x + 8, y) == Some(0x3f)
            && at(x + 12, y) == Some(0x3b)
            && at(x, y + 4) == Some(0x24)
            && at(x + 4, y + 4) == Some(0x06)
            && at(x + 8, y + 4) == Some(0x57)
            && at(x + 12, y + 4) == Some(0x25)
        {
            add(x, y, 4, 2, 6);
        }

        // Compact Kanto houses are complete one-metatile-high drawings,
        // but are authored as left/right blocks. Their upper two tile rows
        // are roof art and their lower two rows are the facade.
        if matches!(first, 0x02 | 0x30) {
            // Wider houses insert complete $09 roof/facade spans between
            // the same end caps (for example Cerulean's residential rows).
            for width_blocks in 2..=6 {
                let last_x = x + ((width_blocks - 1) * 4) as isize;
                if at(last_x, y) == Some(0x03)
                    && (1..width_blocks - 1)
                        .all(|column| at(x + (column * 4) as isize, y) == Some(0x09))
                {
                    add(x, y, width_blocks, 1, 2);
                    break;
                }
            }
        }
        // Route8's underground entrance uses the alternate hipped roof,
        // with the same exact $10/$66 doorway facade as Route7.
        if first == 0x0c
            && at(x + 4, y) == Some(0x0e)
            && at(x, y + 4) == Some(0x10)
            && at(x + 4, y + 4) == Some(0x66)
        {
            add(x, y, 2, 2, 4);
        }
        // Underground entrances at the city/route joins share the blue roof
        // but use their own complete doorway facade (Route7: $10/$66).
        if first == 0x38
            && at(x + 4, y) == Some(0x39)
            && matches!(
                (at(x, y + 4), at(x + 4, y + 4)),
                (Some(0x3c), Some(0x3d)) | (Some(0x10), Some(0x66 | 0x12))
            )
        {
            add(x, y, 2, 2, 4);
        }
    }
}

#[allow(clippy::too_many_arguments)]
fn append_grouped_tree(
    mesh: &mut TerrainMeshData,
    images: &TerrainImageSamples,
    cells: &[&VisualTile],
    shapes: &[CellShape],
    geometry: &GridGeometry,
    placement: TreePlacement,
    claimed: &mut [bool],
) -> Result<(), TerrainMeshError> {
    append_grouped_tree_scaled(
        mesh, images, cells, shapes, geometry, placement, claimed, 1.0,
    )
}

#[allow(clippy::too_many_arguments)]
fn append_grouped_tree_scaled(
    mesh: &mut TerrainMeshData,
    images: &TerrainImageSamples,
    cells: &[&VisualTile],
    shapes: &[CellShape],
    geometry: &GridGeometry,
    placement: TreePlacement,
    claimed: &mut [bool],
    height_scale: f32,
) -> Result<(), TerrainMeshError> {
    append_grouped_tree_scaled_inner(
        mesh,
        images,
        cells,
        shapes,
        geometry,
        placement,
        claimed,
        height_scale,
        true,
    )
}

#[allow(clippy::too_many_arguments)]
fn append_grouped_tree_overlay(
    mesh: &mut TerrainMeshData,
    images: &TerrainImageSamples,
    cells: &[&VisualTile],
    shapes: &[CellShape],
    geometry: &GridGeometry,
    placement: TreePlacement,
    claimed: &mut [bool],
) -> Result<(), TerrainMeshError> {
    append_grouped_tree_scaled_inner(
        mesh, images, cells, shapes, geometry, placement, claimed, 1.0, false,
    )
}

#[allow(clippy::too_many_arguments)]
fn append_grouped_tree_scaled_inner(
    mesh: &mut TerrainMeshData,
    images: &TerrainImageSamples,
    cells: &[&VisualTile],
    shapes: &[CellShape],
    geometry: &GridGeometry,
    placement: TreePlacement,
    claimed: &mut [bool],
    height_scale: f32,
    replace_source_surface: bool,
) -> Result<(), TerrainMeshError> {
    // Authored replacements own their cells; do not draw a second prop over them.
    if replace_source_surface
        && (0..placement.height).any(|dy| {
            (0..placement.width)
                .any(|dx| claimed[(placement.row + dy) * geometry.width + placement.column + dx])
        })
    {
        return Ok(());
    }
    let Some(ground_index) = authored_surface_cell(
        cells,
        shapes,
        placement.ground_tile_index,
        placement.ground_metatile_id,
        if replace_source_surface {
            placement.base_height
        } else {
            0.0
        },
        geometry.tile_height,
    ) else {
        // A clipped source window can contain a complete prop but no usable
        // ground sample. Keep its unclaimed source drawing instead of dropping
        // the entire terrain mesh. Never substitute unrelated ground artwork.
        return Ok(());
    };
    let pixel_width = placement.width * SOURCE_TILE_PIXELS;
    let pixel_height = placement.height * SOURCE_TILE_PIXELS;
    let ground = tile_rgba(images, cells[ground_index])?;
    let mut equals_ground = vec![false; pixel_width * pixel_height];
    let mut drawing = vec![[0_u8; 4]; pixel_width * pixel_height];

    // Segment the complete drawing once. Flooding each 8px source tile in
    // isolation cuts a connected canopy at every tile seam; the reference
    // object path instead treats the whole 16/32px drawing as one silhouette.
    for local_row in 0..placement.height {
        for local_column in 0..placement.width {
            let index =
                (placement.row + local_row) * geometry.width + placement.column + local_column;
            let source = tile_rgba(images, cells[index])?;
            for pixel_y in 0..SOURCE_TILE_PIXELS {
                for pixel_x in 0..SOURCE_TILE_PIXELS {
                    let x = local_column * SOURCE_TILE_PIXELS + pixel_x;
                    let y = local_row * SOURCE_TILE_PIXELS + pixel_y;
                    let source_offset = (pixel_y * SOURCE_TILE_PIXELS + pixel_x) * 4;
                    drawing[y * pixel_width + x]
                        .copy_from_slice(&source[source_offset..source_offset + 4]);
                    equals_ground[y * pixel_width + x] =
                        pixels_equal(source, ground, pixel_x, pixel_y);
                }
            }
        }
    }
    // Palette attributes can make the background painted inside a mixed
    // metatile differ from the nearby plain-ground sample. The reference
    // object path floods the complete drawing's boundary background. Admit
    // the four corner colors as background candidates as well as the exact
    // authored ground, then flood only boundary-connected matches so enclosed
    // highlights and trunk holes remain part of the tree.
    let corner_colors = [
        drawing[0],
        drawing[pixel_width - 1],
        drawing[(pixel_height - 1) * pixel_width],
        drawing[pixel_height * pixel_width - 1],
    ];
    let background_candidates: Vec<bool> = if placement.outline_mask {
        // Black-outline figures can reuse intermediate palette colors in
        // both their body and their painted floor. Preserve the darker
        // connected outline and everything it encloses; flood only the
        // lighter pixels reachable from the complete drawing boundary.
        let rgba = drawing.iter().flat_map(|pixel| *pixel).collect::<Vec<_>>();
        darker_palette_mask(&rgba, 2)
            .into_iter()
            .map(|dark| !dark)
            .collect()
    } else {
        drawing
            .iter()
            .enumerate()
            .map(|(index, pixel)| equals_ground[index] || corner_colors.contains(pixel))
            .collect()
    };
    let removable_ground = if placement.remove_all_ground {
        equals_ground
    } else {
        boundary_connected_mask(pixel_width, pixel_height, &background_candidates)
    };
    let mut solid_pixels: Vec<_> = removable_ground.into_iter().map(|ground| !ground).collect();
    if placement.rounded {
        let rgba: Vec<u8> = drawing.iter().flat_map(|p| *p).collect();
        let outline = darker_palette_mask(&rgba, 1);
        let outside = boundary_connected_mask(
            pixel_width,
            pixel_height,
            &outline.iter().map(|dark| !dark).collect::<Vec<_>>(),
        );
        let enclosed = outside
            .iter()
            .zip(&outline)
            .filter(|(out, dark)| !**out && !**dark)
            .count();
        let boundary = if enclosed < pixel_width * pixel_height / 8 {
            darker_palette_mask(&rgba, 2)
        } else {
            outline
        };
        solid_pixels = boundary_connected_mask(
            pixel_width,
            pixel_height,
            &boundary.iter().map(|dark| !dark).collect::<Vec<_>>(),
        )
        .into_iter()
        .zip(&drawing)
        .map(|(out, pixel)| !out && pixel[3] != 0)
        .collect();
    }
    if placement.width == 2
        && placement.height == 2
        && cells[placement.row * geometry.width + placement.column]
            .source
            .tileset_id
            .as_ref()
            == "ice_path"
    {
        solid_pixels = hull::solid_rock_mask(&solid_pixels, pixel_width, pixel_height);
    }
    let object_tileset = cells[placement.row * geometry.width + placement.column]
        .source
        .tileset_id
        .as_ref();
    if object_tileset == "players_room"
        || (object_tileset == "players_house" && placement.ground_tile_index == 0x11)
    {
        // Cabinet panels and monitor screens remain solid even when a texel
        // shares the wall palette; only the outside is background.
        solid_pixels = hull::solid_rock_mask(&solid_pixels, pixel_width, pixel_height);
    }
    // Scaled Game Corner cabinets are painted over palette-shifted aisle
    // tiles, so equality with the standalone floor sample cannot remove the
    // grid reliably. The vivid pink/yellow/orange cabinet face provides an
    // exact authored crop; retain its bounding casing and discard everything
    // outside it before standing the sprite up.
    if height_scale > 1.0 {
        for cell_y in 0..placement.height {
            for cell_x in 0..placement.width {
                let px0 = cell_x * SOURCE_TILE_PIXELS;
                let py0 = cell_y * SOURCE_TILE_PIXELS;
                let mut bounds = None::<(usize, usize, usize, usize)>;
                for py in py0..py0 + SOURCE_TILE_PIXELS {
                    for px in px0..px0 + SOURCE_TILE_PIXELS {
                        let [r, g, b, _] = drawing[py * pixel_width + px];
                        let vivid = r.max(g).max(b).saturating_sub(r.min(g).min(b)) > 72
                            && r.max(g).max(b) > 160;
                        if vivid {
                            bounds = Some(match bounds {
                                Some((min_x, max_x, min_y, max_y)) => {
                                    (min_x.min(px), max_x.max(px), min_y.min(py), max_y.max(py))
                                }
                                None => (px, px, py, py),
                            });
                        }
                    }
                }
                if let Some((min_x, max_x, min_y, max_y)) = bounds {
                    for py in py0..py0 + SOURCE_TILE_PIXELS {
                        for px in px0..px0 + SOURCE_TILE_PIXELS {
                            solid_pixels[py * pixel_width + px] =
                                px >= min_x && px <= max_x && py >= min_y && py <= max_y;
                        }
                    }
                }
            }
        }
    }

    let surface = if object_tileset == "players_house" && placement.ground_tile_index == 0x11 {
        players_house::fixture_floor(cells, shapes, geometry, placement.base_height).ok_or(
            TerrainMeshError::MissingGroundSample {
                column: placement.column as u32,
                row: placement.row as u32,
                tile_index: crate::players_house::FLOOR_TILE,
            },
        )?
    } else {
        [ground_index; 4]
    };
    for local_row in 0..placement.height {
        for local_column in 0..placement.width {
            let column = placement.column + local_column;
            let row = placement.row + local_row;
            let index = row * geometry.width + column;
            if replace_source_surface {
                claimed[index] = true;
                let (x0, x1, z0, z1) = geometry.bounds(column, row);
                let surface_index = surface[(row % 2) * 2 + column % 2];
                append_top(
                    &mut mesh.textured,
                    [x0, x1, z0, z1],
                    placement.base_height,
                    geometry.uv(
                        surface_index % geometry.width,
                        surface_index / geometry.width,
                    ),
                );
            }
        }
    }

    if mesh.tree_cache.is_some() {
        let origin = [
            geometry.origin_x + placement.column as f32 * geometry.tile_width,
            placement.base_height,
            geometry.origin_z + placement.row as f32 * geometry.tile_height,
        ];
        let key = TreeMeshKey {
            rounded: placement.rounded,
            thickness: placement.card_thickness.to_bits(),
            width: pixel_width,
            height: pixel_height,
            scale: [
                geometry.tile_width.to_bits(),
                (geometry.tile_height * height_scale).to_bits(),
            ],
            mask: solid_pixels.clone(),
            pixels: drawing.clone(),
        };
        if let Some(&index) = mesh.tree_cache.as_ref().and_then(|cache| cache.get(&key)) {
            mesh.tree_instances[index].origins.push(origin);
            return Ok(());
        }
        let mut prototype = TerrainMeshData::default();
        append_tree_hull_geometry(
            &mut prototype,
            geometry,
            placement,
            &solid_pixels,
            &drawing,
            pixel_width,
            pixel_height,
            height_scale,
        );
        for position in &mut prototype.textured.positions {
            for axis in 0..3 {
                position[axis] -= origin[axis];
            }
        }
        let index = mesh.tree_instances.len();
        mesh.tree_instances.push(TreeMeshInstance {
            mesh: prototype.textured,
            origins: vec![origin],
        });
        mesh.tree_cache.as_mut().unwrap().insert(key, index);
    } else {
        append_tree_hull_geometry(
            mesh,
            geometry,
            placement,
            &solid_pixels,
            &drawing,
            pixel_width,
            pixel_height,
            height_scale,
        );
    }
    Ok(())
}

#[allow(clippy::too_many_arguments)]
fn append_tree_hull_geometry(
    mesh: &mut TerrainMeshData,
    geometry: &GridGeometry,
    placement: TreePlacement,
    solid_pixels: &[bool],
    drawing: &[[u8; 4]],
    pixel_width: usize,
    pixel_height: usize,
    height_scale: f32,
) {
    let x0 = geometry.origin_x + placement.column as f32 * geometry.tile_width;
    let x1 = x0 + placement.width as f32 * geometry.tile_width;
    let plane_z =
        geometry.origin_z + (placement.row + placement.height) as f32 * geometry.tile_height;
    let object_height = placement.height as f32 * geometry.tile_height * height_scale;
    let crown_height = placement.base_height + object_height;
    if placement.rounded {
        append_rounded_tree_hull(
            mesh,
            geometry,
            placement,
            &solid_pixels,
            &drawing,
            pixel_width,
            pixel_height,
            crown_height,
        );
        return;
    }
    // Thin props stand vertically in world space. Only animated actors
    // billboard toward the camera; scenery retains its physical orientation.
    let card_cos = 1.0;
    let card_sin = 0.0;
    let solid_at = |x: isize, y: isize| {
        x >= 0
            && y >= 0
            && x < pixel_width as isize
            && y < pixel_height as isize
            && solid_pixels[y as usize * pixel_width + x as usize]
    };
    for pixel_y in 0..pixel_height {
        for pixel_x in 0..pixel_width {
            if !solid_pixels[pixel_y * pixel_width + pixel_x] {
                continue;
            }
            let world_x0 = x0 + pixel_x as f32 * (x1 - x0) / pixel_width as f32;
            let world_x1 = x0 + (pixel_x + 1) as f32 * (x1 - x0) / pixel_width as f32;
            // Source rows measure physical height above the authored foot.
            let local_top = object_height - pixel_y as f32 * object_height / pixel_height as f32;
            let local_bottom =
                object_height - (pixel_y + 1) as f32 * object_height / pixel_height as f32;
            let world_y1 = placement.base_height + local_top * card_cos;
            let world_y0 = placement.base_height + local_bottom * card_cos;
            let world_z1 = plane_z - local_top * card_sin;
            let world_z0 = plane_z - local_bottom * card_sin;
            let cell_column = placement.column + pixel_x / SOURCE_TILE_PIXELS;
            let cell_row = placement.row + pixel_y / SOURCE_TILE_PIXELS;
            let (u0, u1, v0, v1) = geometry.uv(cell_column, cell_row);
            let local_x = pixel_x % SOURCE_TILE_PIXELS;
            let local_y = pixel_y % SOURCE_TILE_PIXELS;
            let pu0 = lerp_pixel(u0, u1, local_x);
            let pu1 = lerp_pixel(u0, u1, local_x + 1);
            let pv0 = lerp_pixel(v0, v1, local_y);
            let pv1 = lerp_pixel(v0, v1, local_y + 1);
            append_quad(
                &mut mesh.textured,
                [
                    [world_x1, world_y0, world_z0],
                    [world_x1, world_y1, world_z1],
                    [world_x0, world_y1, world_z1],
                    [world_x0, world_y0, world_z0],
                ],
                [0.0, card_sin, card_cos],
                [[pu1, pv1], [pu1, pv0], [pu0, pv0], [pu0, pv1]],
                TEXTURED_SHADE,
            );
            if placement.card_thickness > 0.0 {
                let dy = card_sin * placement.card_thickness;
                let dz = card_cos * placement.card_thickness;
                let back = |p: [f32; 3]| [p[0], p[1] - dy, p[2] - dz];
                let front_bl = [world_x0, world_y0, world_z0];
                let front_br = [world_x1, world_y0, world_z0];
                let front_tr = [world_x1, world_y1, world_z1];
                let front_tl = [world_x0, world_y1, world_z1];
                let shade = [0.78, 0.78, 0.78, 1.0];
                // Generated depth carries paint from inside the silhouette,
                // not the outer black outline extruded into a dark slab.
                let surface_uv = |dx: isize, dy: isize| {
                    let mut source_x = pixel_x;
                    let mut source_y = pixel_y;
                    for distance in 1..=4 {
                        let nx = pixel_x as isize + dx * distance;
                        let ny = pixel_y as isize + dy * distance;
                        if solid_at(nx, ny) {
                            let candidate = drawing[ny as usize * pixel_width + nx as usize];
                            let edge = drawing[pixel_y * pixel_width + pixel_x];
                            let luma = |p: [u8; 4]| {
                                u16::from(p[0]) * 3 + u16::from(p[1]) * 6 + u16::from(p[2])
                            };
                            if luma(candidate) > luma(edge) {
                                source_x = nx as usize;
                                source_y = ny as usize;
                                break;
                            }
                        }
                    }
                    let (u0, u1, v0, v1) = geometry.uv(
                        placement.column + source_x / 8,
                        placement.row + source_y / 8,
                    );
                    [[
                        u0 + (u1 - u0) * ((source_x % 8) as f32 + 0.5) / 8.0,
                        v0 + (v1 - v0) * ((source_y % 8) as f32 + 0.5) / 8.0,
                    ]; 4]
                };
                append_quad(
                    &mut mesh.textured,
                    [
                        back(front_br),
                        back(front_bl),
                        back(front_tl),
                        back(front_tr),
                    ],
                    [0.0, -card_sin, -card_cos],
                    [[(pu0 + pu1) * 0.5, (pv0 + pv1) * 0.5]; 4],
                    shade,
                );
                if !solid_at(pixel_x as isize - 1, pixel_y as isize) {
                    append_quad(
                        &mut mesh.textured,
                        [front_bl, back(front_bl), back(front_tl), front_tl],
                        [-1.0, 0.0, 0.0],
                        surface_uv(1, 0),
                        shade,
                    );
                }
                if !solid_at(pixel_x as isize + 1, pixel_y as isize) {
                    append_quad(
                        &mut mesh.textured,
                        [front_tr, back(front_tr), back(front_br), front_br],
                        [1.0, 0.0, 0.0],
                        surface_uv(-1, 0),
                        shade,
                    );
                }
                if !solid_at(pixel_x as isize, pixel_y as isize - 1) {
                    append_quad(
                        &mut mesh.textured,
                        [front_tl, back(front_tl), back(front_tr), front_tr],
                        [0.0, card_cos, -card_sin],
                        surface_uv(0, 1),
                        shade,
                    );
                }
                if !solid_at(pixel_x as isize, pixel_y as isize + 1) {
                    append_quad(
                        &mut mesh.textured,
                        [front_br, back(front_br), back(front_bl), front_bl],
                        [0.0, -card_cos, card_sin],
                        surface_uv(0, -1),
                        shade,
                    );
                }
            }
        }
    }
}

#[allow(clippy::too_many_arguments)]
fn append_rounded_tree_hull(
    mesh: &mut TerrainMeshData,
    geometry: &GridGeometry,
    placement: TreePlacement,
    solid_pixels: &[bool],
    drawing: &[[u8; 4]],
    pixel_width: usize,
    pixel_height: usize,
    crown_height: f32,
) {
    let x0 = geometry.origin_x + placement.column as f32 * geometry.tile_width;
    let sx = geometry.tile_width / SOURCE_TILE_PIXELS as f32;
    let sy = (crown_height - placement.base_height) / pixel_height as f32;
    // The drawing's lower cell is the object's plot; upper rows represent
    // height. Center the depth there, not halfway up the source drawing.
    let z0 = geometry.origin_z + (placement.row + placement.height) as f32 * geometry.tile_height
        - pixel_width as f32 * sx;
    let luminance = |p: [u8; 4]| u16::from(p[0]) * 3 + u16::from(p[1]) * 6 + u16::from(p[2]);
    let darkest = drawing.iter().copied().map(luminance).min().unwrap_or(0);
    for face in hull::round_hull_faces(solid_pixels, pixel_width, pixel_height) {
        let [mut px, mut py] = face.source;
        if face.cap_interior {
            if let Some(row) = (py + 2..=(py + 4).min(pixel_height - 1)).find(|&y| {
                solid_pixels[y * pixel_width + px]
                    && luminance(drawing[y * pixel_width + px]) > darkest
            }) {
                py = row;
            }
        } else if face.normal[0] != 0.0 {
            // Find the nearest body texel inward from the drawn outline.
            if let Some(x) = (0..pixel_width)
                .filter(|&x| {
                    solid_pixels[py * pixel_width + x]
                        && luminance(drawing[py * pixel_width + x]) > darkest
                })
                .min_by_key(|&x| x.abs_diff(px))
            {
                px = x;
            }
        }
        let (u0, u1, v0, v1) = geometry.uv(
            placement.column + px / SOURCE_TILE_PIXELS,
            placement.row + py / SOURCE_TILE_PIXELS,
        );
        let u = lerp_pixel(u0, u1, px % SOURCE_TILE_PIXELS) + (u1 - u0) / 16.0;
        let v = lerp_pixel(v0, v1, py % SOURCE_TILE_PIXELS) + (v1 - v0) / 16.0;
        let shade = if face.normal[2] < 0.0 {
            0.68
        } else if face.normal[1] < 0.0 {
            0.55
        } else if face.normal[0] != 0.0 {
            0.78
        } else {
            1.0
        };
        append_quad(
            &mut mesh.textured,
            face.corners.map(|p| {
                [
                    x0 + p[0] * sx,
                    placement.base_height + p[1] * sy,
                    z0 + p[2] * sx,
                ]
            }),
            face.normal,
            [[u, v]; 4],
            [shade, shade, shade, 1.0],
        );
    }
}

fn is_complete_rock_formation(
    cells: &[&VisualTile],
    geometry: &GridGeometry,
    placement: BuildingPlacement,
) -> bool {
    let source = &cells[placement.row * geometry.width + placement.column].source;
    let kanto = placement.width == 16
        && placement.height == 8
        && placement.roof_rows == 6
        && source.tileset_id.as_ref() == "kanto"
        && source.metatile_id == 0x3e;
    let johto = placement.width == 12
        && placement.height == 8
        && placement.roof_rows == 6
        && source.tileset_id.as_ref() == "johto"
        && source.metatile_id == 0x6a;
    let ice_path = placement.width >= 8
        && placement.width % 4 == 0
        && placement.height == 8
        && placement.roof_rows == 6
        && source.tileset_id.as_ref() == "ice_path"
        && source.metatile_id == 0x04;
    kanto || johto || ice_path
}

fn append_pixel_building(
    mesh: &mut TerrainMeshData,
    images: &TerrainImageSamples,
    cells: &[&VisualTile],
    geometry: &GridGeometry,
    map_id: &str,
    placement: BuildingPlacement,
    claimed: &mut [bool],
) -> Result<(), TerrainMeshError> {
    let source_shapes = cells
        .iter()
        .map(|tile| shape_for_source(&tile.source))
        .collect::<Vec<_>>();
    let ground_index = authored_ground_cell(cells, &source_shapes, placement.ground_tile_index)
        .or_else(|| common_flat_ground_outside(cells, &source_shapes, geometry, placement))
        .ok_or(TerrainMeshError::MissingGroundSample {
            column: placement.column as u32,
            row: placement.row as u32,
            tile_index: placement.ground_tile_index,
        })?;
    let pixel_width = placement.width * SOURCE_TILE_PIXELS;
    let pixel_height = placement.height * SOURCE_TILE_PIXELS;
    let roof_pixels = placement.roof_rows * SOURCE_TILE_PIXELS;
    let mut luminance = vec![0_u16; pixel_width * pixel_height];

    for local_row in 0..placement.height {
        for local_column in 0..placement.width {
            let index =
                (placement.row + local_row) * geometry.width + placement.column + local_column;
            claimed[index] = true;
            let source = tile_rgba(images, cells[index])?;
            for pixel_y in 0..SOURCE_TILE_PIXELS {
                for pixel_x in 0..SOURCE_TILE_PIXELS {
                    let x = local_column * SOURCE_TILE_PIXELS + pixel_x;
                    let y = local_row * SOURCE_TILE_PIXELS + pixel_y;
                    let offset = (pixel_y * SOURCE_TILE_PIXELS + pixel_x) * 4;
                    luminance[y * pixel_width + x] = u16::from(source[offset]) * 3
                        + u16::from(source[offset + 1]) * 6
                        + u16::from(source[offset + 2]);
                }
            }
            let (x0, x1, z0, z1) =
                geometry.bounds(placement.column + local_column, placement.row + local_row);
            append_top(
                &mut mesh.textured,
                [x0, x1, z0, z1],
                0.0,
                geometry.uv(ground_index % geometry.width, ground_index / geometry.width),
            );
        }
    }

    let mut shades = luminance.clone();
    shades.sort_unstable();
    shades.dedup();
    let light_threshold = shades[shades.len().saturating_sub(2)];
    let light_pixels: Vec<_> = luminance
        .iter()
        .copied()
        .map(|luminance| luminance >= light_threshold)
        .collect();
    let outside = boundary_connected_mask(pixel_width, pixel_height, &light_pixels);
    let inside: Vec<_> = outside.into_iter().map(|outside| !outside).collect();
    let pixel_x_size = geometry.tile_width / SOURCE_TILE_PIXELS as f32;
    let pixel_z_size = geometry.tile_height / SOURCE_TILE_PIXELS as f32;
    let wall_course_height = (pixel_height - roof_pixels) as f32 * pixel_z_size;
    let (building_x0, _, building_z0, _) = geometry.bounds(placement.column, placement.row);
    let lighthouse_depth = lighthouse_depth_pixels(
        placement.width,
        placement.height,
        placement.roof_rows,
        &cells[placement.row * geometry.width + placement.column].source,
    );
    let tall_lighthouse = lighthouse_depth.is_some();
    let kanto_cliff_mound = placement.width == 16
        && placement.height == 8
        && placement.roof_rows == 6
        && cells[placement.row * geometry.width + placement.column]
            .source
            .tileset_id
            .as_ref()
            == "kanto"
        && cells[placement.row * geometry.width + placement.column]
            .source
            .metatile_id
            == 0x3e;
    let johto_closed_mound = placement.width == 12
        && placement.height == 8
        && placement.roof_rows == 6
        && cells[placement.row * geometry.width + placement.column]
            .source
            .tileset_id
            .as_ref()
            == "johto"
        && cells[placement.row * geometry.width + placement.column]
            .source
            .metatile_id
            == 0x6a;
    let ice_path_plateau = placement.width >= 8
        && placement.width % 4 == 0
        && placement.height == 8
        && placement.roof_rows == 6
        && cells[placement.row * geometry.width + placement.column]
            .source
            .tileset_id
            .as_ref()
            == "ice_path"
        && cells[placement.row * geometry.width + placement.column]
            .source
            .metatile_id
            == 0x04;
    let cliff_mound = kanto_cliff_mound || johto_closed_mound || ice_path_plateau;
    let burned_tower_roof = burned_tower_roof_style(
        placement.width,
        placement.height,
        placement.roof_rows,
        &cells[placement.row * geometry.width + placement.column].source,
    );
    let first_building_source = &cells[placement.row * geometry.width + placement.column].source;
    let celadon_department_store = is_celadon_department_store(
        map_id,
        placement.width,
        placement.height,
        placement.roof_rows,
        first_building_source,
    );
    let tower_storeys = tin_tower_storeys(
        map_id,
        placement.width,
        placement.height,
        placement.roof_rows,
        first_building_source,
    );
    let mut wall_height = wall_course_height * tower_storeys as f32;
    // Celadon's department store is a four-storey landmark drawn in only
    // twelve source-pixel rows below its cap. At the pitched camera's 45°
    // projection, preserving those rows at ordinary one-pixel height
    // compresses the tower until its roof is prominently visible. Keep every
    // native facade texel, but give each course landmark height so the roof
    // rises above the normal street framing (and may be naturally cropped),
    // matching the building's authored scale rather than treating it as a
    // three-course house.
    let facade_height_scale = building_facade_height_scale(celadon_department_store);
    if celadon_department_store {
        wall_height *= facade_height_scale;
    }
    let game_corner_box = is_goldenrod_game_corner(cells, geometry, placement);
    let kanto_plan_roof = first_building_source.tileset_id.as_ref() == "kanto"
        && matches!(
            first_building_source.metatile_id,
            0x02 | 0x30 | 0x38 | 0x0c | 0x20
        );
    let battle_tower_landmark = first_building_source.tileset_id.as_ref() == "battle_tower_outside";
    // The repeated four-row city houses are compact boxes, not landmark
    // facade cards. All buildings use source-pixel faces; this distinction
    // controls only whether their footprint has inset walls.
    let compact_modern_box = first_building_source.tileset_id.as_ref() == "johto_modern"
        && placement.height == 4
        && placement.roof_rows == 2
        && placement.width == 4;
    let full_width_modern_walls =
        first_building_source.tileset_id.as_ref() == "johto_modern" && !compact_modern_box;
    let traditional_gable =
        uses_center_ridge_roof(placement.height, placement.roof_rows, first_building_source);
    let museum_ridge = uses_kanto_museum_ridge(
        placement.width,
        placement.height,
        placement.roof_rows,
        first_building_source,
    );
    let gabled_roof = traditional_gable || museum_ridge;
    if cliff_mound {
        wall_height = crate::cave::MOUND_FACE_HEIGHT * pixel_z_size;
    }
    // The visible doorway must remain on the drawing's original south edge:
    // gameplay warps and actor feet are authored against that exact edge.
    // Folding at the roof/facade seam moved every door north by the facade
    // height, so a player standing on the entrance tile appeared several
    // cells away in 2.5D. Grow all building depth northward from the original
    // south edge, exactly as the reference building placement does.
    let facade_z = building_facade_plane_z(building_z0, pixel_height, pixel_z_size);
    // Keep the facade/door on its original source seam and grow the building
    // northward behind it. This adds honest footprint depth without moving
    // warps, actors, or the visible doorway south across the map.
    let roof_depth_pixels = if let Some(style) = burned_tower_roof {
        style.depth_pixels
    } else if let Some(depth_pixels) = lighthouse_depth {
        depth_pixels
    } else {
        // Keep the footprint compact enough for Crystal's dense town layout:
        // use the authored roof band as depth. Full drawing-height footprints
        // caused nearby buildings to dominate the camera and obscure streets.
        roof_pixels
    };
    let roof_back_z = facade_z - roof_depth_pixels as f32 * pixel_z_size;

    // The drawing's outer silhouette is the roof shape. This is the key
    // distinction between a voxelized building and a rectangular box wearing
    // roof pixels: tapered ends become gables while the authored roof band
    // remains top-facing. A small horizontal median rejects isolated antenna,
    // highlight, and damaged-roof pixels without flattening the whole profile.
    let roof_top = if game_corner_box || kanto_plan_roof {
        // The original sprite bakes fake perspective into its outer columns.
        // Game Corner is intentionally the same clean box grammar as the gym:
        // one rectangular roof slab above one straight facade and closed sides.
        vec![0; pixel_width]
    } else {
        measured_roof_profile(&inside, pixel_width, roof_pixels)
    };
    let darkest = shades[0];
    let facade_columns: Vec<_> = (0..pixel_width)
        .filter(|&x| (roof_pixels..pixel_height).any(|y| inside[y * pixel_width + x]))
        .collect();
    let facade_left = facade_columns.first().copied().unwrap_or(0);
    let facade_right = facade_columns
        .last()
        .copied()
        .unwrap_or(pixel_width.saturating_sub(1));
    let inset_house_walls = tower_storeys == 1
        && !tall_lighthouse
        && !cliff_mound
        && burned_tower_roof.is_none()
        && !full_width_modern_walls;
    let body_left = if inset_house_walls {
        facade_left
            .max(HOUSE_WALL_INSET_PIXELS)
            .min(pixel_width.saturating_sub(1))
    } else {
        facade_left
    };
    let body_right = if inset_house_walls {
        facade_right
            .min(pixel_width.saturating_sub(HOUSE_WALL_INSET_PIXELS + 1))
            .max(body_left)
    } else {
        facade_right
    };
    let building_x1 = building_x0 + pixel_width as f32 * pixel_x_size;
    let wall_x0 = if inset_house_walls {
        building_x0 + body_left as f32 * pixel_x_size
    } else {
        building_x0
    };
    let wall_x1 = if inset_house_walls {
        building_x0 + (body_right + 1) as f32 * pixel_x_size
    } else {
        building_x1
    };
    let recessed = facade_recess_mask(
        &inside,
        &luminance,
        pixel_width,
        pixel_height,
        roof_pixels,
        darkest,
    );
    if crate::building_style::native_structure_tileset(first_building_source.tileset_id.as_ref())
        == "johto"
        && tower_storeys == 1
        && !tall_lighthouse
        && !cliff_mound
        && burned_tower_roof.is_none()
    {
        house_shell::append(
            mesh, geometry, placement, &inside, &luminance, &roof_top, &recessed, body_left,
            body_right,
        );
        return Ok(());
    }
    let recess_depth = pixel_z_size;
    for storey in 0..tower_storeys {
        for y in roof_pixels..pixel_height {
            for x in 0..pixel_width {
                // Background flooding is valid for discovering a roof's outer
                // silhouette, but not for a facade: Crystal commonly paints pale
                // siding with the same palette entry as the surrounding ground.
                // Dropping those pixels hollowed the Game Corner and reduced the
                // repeated $12/$13 houses to roof-like fragments. A catalogued
                // building owns its complete facade rectangle; only explicitly
                // framed panes are recessed below that plane.
                if (inset_house_walls && !(body_left..=body_right).contains(&x))
                    || (cliff_mound && (x < 16 || x >= pixel_width - 16))
                {
                    continue;
                }
                let x0 = building_x0 + x as f32 * pixel_x_size;
                let x1 = x0 + pixel_x_size;
                let top = storey as f32 * wall_course_height
                    + (pixel_height - y) as f32 * pixel_z_size * facade_height_scale;
                let bottom = top - pixel_z_size * facade_height_scale;
                let source_x = if game_corner_box {
                    6 + x * (pixel_width - 12) / pixel_width
                } else if storey > 0 && tower_storeys > 1 {
                    tin_tower_upper_source_x(pixel_width, x)
                } else {
                    x
                };
                let is_recessed = recessed[y * pixel_width + source_x];
                let front_z = facade_z - is_recessed.then_some(recess_depth).unwrap_or(0.0);
                append_quad(
                    &mut mesh.textured,
                    [
                        [x1, bottom, front_z],
                        [x1, top, front_z],
                        [x0, top, front_z],
                        [x0, bottom, front_z],
                    ],
                    [0.0, 0.0, 1.0],
                    source_pixel_uv(geometry, placement, source_x, y, true),
                    TEXTURED_SHADE,
                );
                if is_recessed {
                    let open = |nx: isize, ny: isize| {
                        nx < 0
                            || ny < roof_pixels as isize
                            || nx >= pixel_width as isize
                            || ny >= pixel_height as isize
                            || {
                                let neighbor_x = if storey > 0 && tower_storeys > 1 {
                                    tin_tower_upper_source_x(pixel_width, nx as usize)
                                } else {
                                    nx as usize
                                };
                                !recessed[ny as usize * pixel_width + neighbor_x]
                            }
                    };
                    if open(x as isize - 1, y as isize) {
                        append_solid_quad(
                            &mut mesh.solid,
                            [
                                [x0, bottom, facade_z],
                                [x0, top, facade_z],
                                [x0, top, front_z],
                                [x0, bottom, front_z],
                            ],
                            [1.0, 0.0, 0.0],
                            solid_color(SolidKind::Building, Direction::West),
                        );
                    }
                    if open(x as isize + 1, y as isize) {
                        append_solid_quad(
                            &mut mesh.solid,
                            [
                                [x1, bottom, front_z],
                                [x1, top, front_z],
                                [x1, top, facade_z],
                                [x1, bottom, facade_z],
                            ],
                            [-1.0, 0.0, 0.0],
                            solid_color(SolidKind::Building, Direction::East),
                        );
                    }
                    if open(x as isize, y as isize - 1) {
                        append_solid_quad(
                            &mut mesh.solid,
                            [
                                [x0, top, front_z],
                                [x1, top, front_z],
                                [x1, top, facade_z],
                                [x0, top, facade_z],
                            ],
                            [0.0, -1.0, 0.0],
                            solid_color(SolidKind::Building, Direction::North),
                        );
                    }
                    if open(x as isize, y as isize + 1) {
                        append_solid_quad(
                            &mut mesh.solid,
                            [
                                [x0, bottom, facade_z],
                                [x1, bottom, facade_z],
                                [x1, bottom, front_z],
                                [x0, bottom, front_z],
                            ],
                            [0.0, 1.0, 0.0],
                            solid_color(SolidKind::Building, Direction::South),
                        );
                    }
                }
            }
        }
    }

    // The roof drawing is not a generic front-to-back gable. Following the
    // reference building voxelizer, its silhouette controls elevation across
    // X while the authored roof rows map over depth. A shallow constant-
    // thickness slab preserves the drawn eave instead of turning every house
    // into the same triangular prism.
    let roof_slab_pixels = if let Some(style) = burned_tower_roof {
        style.slab_pixels
    } else if cliff_mound {
        0
    } else {
        roof_pixels.min(4)
    };
    let roof_height_at =
        |x: usize| roof_slab_height(wall_height, roof_slab_pixels, roof_top[x], pixel_z_size);
    let roof_rise = roof_pixels as f32 * pixel_z_size;
    let pitched_height_at_depth =
        |depth: f32| gabled_roof_height(wall_height, roof_rise, depth, roof_depth_pixels as f32);
    if cliff_mound {
        append_kanto_cliff_cap(
            mesh,
            geometry,
            placement,
            &inside,
            roof_pixels,
            pixel_width,
            building_x0,
            roof_back_z,
            wall_height,
            pixel_x_size,
            pixel_z_size,
        );
    } else {
        if kanto_plan_roof {
            append_plan_shaped_roof(
                &mut mesh.textured,
                &mut mesh.solid,
                &inside,
                geometry,
                placement,
                roof_pixels,
                roof_depth_pixels,
                building_x0,
                roof_back_z,
                wall_height,
                pixel_x_size,
                pixel_z_size,
            );
        }
        for depth_pixel in 0..roof_depth_pixels {
            if kanto_plan_roof {
                continue;
            }
            let z0 = roof_back_z + depth_pixel as f32 * pixel_z_size;
            let z1 = z0 + pixel_z_size;
            for x in 0..pixel_width {
                if roof_top[x] == roof_pixels {
                    continue;
                }
                let x0 = building_x0 + x as f32 * pixel_x_size;
                let x1 = x0 + pixel_x_size;
                let north_height = if gabled_roof {
                    pitched_height_at_depth(depth_pixel as f32)
                } else {
                    roof_height_at(x)
                };
                let south_height = if gabled_roof {
                    pitched_height_at_depth((depth_pixel + 1) as f32)
                } else {
                    north_height
                };
                let source_y = roof_source_row(depth_pixel, roof_depth_pixels, roof_pixels)
                    .max(roof_top[x])
                    .min(roof_pixels - 1);
                if cliff_mound && !inside[source_y * pixel_width + x] {
                    continue;
                }
                if battle_tower_landmark && !inside[source_y * pixel_width + x] {
                    // The tower sprite contains background between overlapping
                    // roof courses. Once those courses are separated in 3D,
                    // that transparent interval exposes the synthesized lawn
                    // below. Close it with untextured implied roof material;
                    // never paint the source background onto the landmark.
                    append_solid_quad(
                        &mut mesh.solid,
                        [
                            [x0, north_height, z0],
                            [x0, south_height, z1],
                            [x1, south_height, z1],
                            [x1, north_height, z0],
                        ],
                        [0.0, 1.0, 0.0],
                        [0.46, 0.42, 0.38, 1.0],
                    );
                    continue;
                }
                append_quad(
                    &mut mesh.textured,
                    [
                        [x0, north_height, z0],
                        [x0, south_height, z1],
                        [x1, south_height, z1],
                        [x1, north_height, z0],
                    ],
                    if gabled_roof {
                        Vec3::new(0.0, pixel_z_size, north_height - south_height)
                            .normalize()
                            .to_array()
                    } else {
                        [0.0, 1.0, 0.0]
                    },
                    source_pixel_uv(geometry, placement, x, source_y, false),
                    [0.95, 0.95, 0.95, 1.0],
                );
            }
        }

        // Fold the drawing's own edge rows around the slab. Every fascia texel
        // remains one world pixel high; no black outline or roof stripe is
        // stretched down an arbitrary sidewall.
        for x in 0..pixel_width {
            if kanto_plan_roof {
                continue;
            }
            if roof_top[x] == roof_pixels {
                continue;
            }
            let x0 = building_x0 + x as f32 * pixel_x_size;
            let x1 = x0 + pixel_x_size;
            let levels = if gabled_roof {
                TRADITIONAL_ROOF_FASCIA_PIXELS.min(roof_pixels)
            } else {
                ((roof_height_at(x) - wall_height) / pixel_z_size).round() as usize
            };
            for level in 0..levels {
                let bottom = wall_height + level as f32 * pixel_z_size;
                let top = bottom + pixel_z_size;
                let south_source_y = roof_pixels - levels + level;
                let north_source_y = (levels - 1 - level).min(roof_pixels - 1);
                append_quad(
                    &mut mesh.textured,
                    [
                        [x1, bottom, facade_z],
                        [x1, top, facade_z],
                        [x0, top, facade_z],
                        [x0, bottom, facade_z],
                    ],
                    [0.0, 0.0, 1.0],
                    source_pixel_uv(geometry, placement, x, south_source_y, true),
                    TEXTURED_SHADE,
                );
                append_quad(
                    &mut mesh.textured,
                    [
                        [x0, bottom, roof_back_z],
                        [x0, top, roof_back_z],
                        [x1, top, roof_back_z],
                        [x1, bottom, roof_back_z],
                    ],
                    [0.0, 0.0, -1.0],
                    source_pixel_uv(geometry, placement, x, north_source_y, true),
                    [0.68, 0.68, 0.68, 1.0],
                );
            }
        }
    }

    if !cliff_mound {
        // Close the underside of the eaves created by the inset house body.
        // Without these two narrow soffits the roof overhang exposes the sky
        // between its outer fascia and the side wall—the visible corner gap
        // that made adjacent houses look disconnected.
        if inset_house_walls {
            if wall_x0 > building_x0 {
                append_solid_quad(
                    &mut mesh.solid,
                    [
                        [building_x0, wall_height, roof_back_z],
                        [building_x0, wall_height, facade_z],
                        [wall_x0, wall_height, facade_z],
                        [wall_x0, wall_height, roof_back_z],
                    ],
                    [0.0, -1.0, 0.0],
                    solid_color(SolidKind::Building, Direction::North),
                );
            }
            if wall_x1 < building_x1 {
                append_solid_quad(
                    &mut mesh.solid,
                    [
                        [wall_x1, wall_height, roof_back_z],
                        [wall_x1, wall_height, facade_z],
                        [building_x1, wall_height, facade_z],
                        [building_x1, wall_height, roof_back_z],
                    ],
                    [0.0, -1.0, 0.0],
                    solid_color(SolidKind::Building, Direction::North),
                );
            }
        }

        for storey in 0..tower_storeys {
            for source_y in roof_pixels..pixel_height {
                // The department store's full-height windows belong only
                // to the front. Carry its authored outer frame backward;
                // dominant-color selection otherwise chooses the broad
                // window field and visibly wraps it over the top corners.
                let (west_source_x, east_source_x) = if celadon_department_store {
                    (0, pixel_width - 1)
                } else {
                    (
                        facade_side_course_x(
                            &inside,
                            &luminance,
                            pixel_width,
                            source_y,
                            darkest,
                            false,
                        ),
                        facade_side_course_x(
                            &inside,
                            &luminance,
                            pixel_width,
                            source_y,
                            darkest,
                            true,
                        ),
                    )
                };
                let y_top = storey as f32 * wall_course_height * facade_height_scale
                    + (pixel_height - source_y) as f32 * pixel_z_size * facade_height_scale;
                let y_bottom = y_top - pixel_z_size * facade_height_scale;
                for depth_pixel in 0..roof_depth_pixels {
                    let z0 = roof_back_z + depth_pixel as f32 * pixel_z_size;
                    let z1 = z0 + pixel_z_size;
                    // A facade side is the drawing's visible edge carried backward
                    // through the building depth. Sweeping across the entire source
                    // tile here repeatedly sampled its black window/outline pixels,
                    // producing nearly black sidewalls. The reference building fold
                    // clamps to the measured edge course; preserve that exact course
                    // at every depth pixel instead of inventing new side artwork.
                    append_quad(
                        &mut mesh.textured,
                        [
                            [wall_x0, y_bottom, z1],
                            [wall_x0, y_top, z1],
                            [wall_x0, y_top, z0],
                            [wall_x0, y_bottom, z0],
                        ],
                        [-1.0, 0.0, 0.0],
                        source_pixel_uv(geometry, placement, west_source_x, source_y, true),
                        [0.78, 0.78, 0.78, 1.0],
                    );
                    append_quad(
                        &mut mesh.textured,
                        [
                            [wall_x1, y_bottom, z0],
                            [wall_x1, y_top, z0],
                            [wall_x1, y_top, z1],
                            [wall_x1, y_bottom, z1],
                        ],
                        [1.0, 0.0, 0.0],
                        source_pixel_uv(geometry, placement, east_source_x, source_y, true),
                        [0.86, 0.86, 0.86, 1.0],
                    );
                }
            }
        }

        // Close the rear with wall courses. Doors and windows in the source
        // facade belong to the front and must not be mirrored onto the back.
        for storey in 0..tower_storeys {
            for source_y in roof_pixels..pixel_height {
                let rear_source_x = if celadon_department_store {
                    0
                } else {
                    facade_side_course_x(&inside, &luminance, pixel_width, source_y, darkest, false)
                };
                let y_top = storey as f32 * wall_course_height * facade_height_scale
                    + (pixel_height - source_y) as f32 * pixel_z_size * facade_height_scale;
                let y_bottom = y_top - pixel_z_size * facade_height_scale;
                for x in body_left..=body_right {
                    let x0 = building_x0 + x as f32 * pixel_x_size;
                    let x1 = x0 + pixel_x_size;
                    append_quad(
                        &mut mesh.textured,
                        [
                            [x0, y_bottom, roof_back_z],
                            [x0, y_top, roof_back_z],
                            [x1, y_top, roof_back_z],
                            [x1, y_bottom, roof_back_z],
                        ],
                        [0.0, 0.0, -1.0],
                        source_pixel_uv(geometry, placement, rear_source_x, source_y, true),
                        [0.68, 0.68, 0.68, 1.0],
                    );
                }
            }
        }
    }

    if !cliff_mound && !kanto_plan_roof {
        for (x, source_tile_x, normal, shade, reverse) in [
            (building_x0, 0, [-1.0, 0.0, 0.0], 0.78, false),
            (
                building_x1,
                pixel_width.saturating_sub(SOURCE_TILE_PIXELS),
                [1.0, 0.0, 0.0],
                0.86,
                true,
            ),
        ] {
            let edge_x = if reverse {
                pixel_width - 1
            } else {
                source_tile_x
            };
            if roof_top[edge_x] == roof_pixels {
                continue;
            }
            // Physical depth and source roof rows are normally equal, but
            // large landmarks deliberately repeat their native roof courses
            // over a bounded footprint. Side iteration must follow geometry
            // depth; `roof_source_row` maps that depth back into source art.
            let side_depth_pixels = roof_depth_pixels;
            for depth_pixel in 0..side_depth_pixels {
                let z0 = facade_z - side_depth_pixels as f32 * pixel_z_size
                    + depth_pixel as f32 * pixel_z_size;
                let z1 = z0 + pixel_z_size;
                let top = if gabled_roof {
                    pitched_height_at_depth(depth_pixel as f32)
                } else {
                    roof_height_at(edge_x)
                };
                let levels = ((top - wall_height) / pixel_z_size).round() as usize;
                // A generated side carries the drawing's outermost edge
                // backward through depth. Sweeping through all eight source
                // columns repeats windows, roof stripes, and highlights down
                // the side (most visibly on Kanto's cyan caps), making a flat
                // rectangular roof look stepped. The top surface already owns
                // the complete roof drawing; the side owns only this edge.
                let course_x = edge_x;
                for level in 0..levels {
                    let bottom = wall_height + level as f32 * pixel_z_size;
                    let band_top = bottom + pixel_z_size;
                    let positions = if normal[0] < 0.0 {
                        [
                            [x, bottom, z1],
                            [x, band_top, z1],
                            [x, band_top, z0],
                            [x, bottom, z0],
                        ]
                    } else {
                        [
                            [x, bottom, z0],
                            [x, band_top, z0],
                            [x, band_top, z1],
                            [x, bottom, z1],
                        ]
                    };
                    append_quad(
                        &mut mesh.textured,
                        positions,
                        normal,
                        source_pixel_uv(
                            geometry,
                            placement,
                            course_x,
                            roof_source_row(depth_pixel, roof_depth_pixels, roof_pixels),
                            true,
                        ),
                        [shade, shade, shade, 1.0],
                    );
                }
            }
        }
    }
    Ok(())
}

#[allow(clippy::too_many_arguments)]
fn append_kanto_cliff_cap(
    mesh: &mut TerrainMeshData,
    geometry: &GridGeometry,
    placement: BuildingPlacement,
    _inside: &[bool],
    depth: usize,
    width: usize,
    origin_x: f32,
    origin_z: f32,
    height: f32,
    pixel_x_size: f32,
    pixel_z_size: f32,
) {
    // The outer strips depict vertical rock faces. Fold those strips off
    // the top instead of painting them twice and flaring beyond the plot.
    let slope_pixels = SOURCE_TILE_PIXELS * 2;
    let bounds = |_row: usize| Some((slope_pixels, width - slope_pixels));
    let batter = 0.0;
    let uv = |x: usize, y: usize| {
        [
            (placement.column * SOURCE_TILE_PIXELS + x) as f32
                / (geometry.width * SOURCE_TILE_PIXELS) as f32,
            (placement.row * SOURCE_TILE_PIXELS + y) as f32
                / (geometry.height * SOURCE_TILE_PIXELS) as f32,
        ]
    };

    for row in 0..depth {
        let Some((left0, right0)) = bounds(row) else {
            continue;
        };
        let (left1, right1) = bounds((row + 1).min(depth - 1)).unwrap_or((left0, right0));
        let z0 = origin_z + row as f32 * pixel_z_size;
        let z1 = z0 + pixel_z_size;
        let lx0 = origin_x + left0 as f32 * pixel_x_size;
        let lx1 = origin_x + left1 as f32 * pixel_x_size;
        let rx0 = origin_x + right0 as f32 * pixel_x_size;
        let rx1 = origin_x + right1 as f32 * pixel_x_size;

        append_quad(
            &mut mesh.textured,
            [
                [lx0, height, z0],
                [lx1, height, z1],
                [rx1, height, z1],
                [rx0, height, z0],
            ],
            [0.0, 1.0, 0.0],
            [
                uv(left0, row),
                uv(left1, row + 1),
                uv(right1, row + 1),
                uv(right0, row),
            ],
            BANK_TOP_SHADE,
        );
        let west_normal = Vec3::new(-height, batter, 0.0).normalize().to_array();
        let east_normal = Vec3::new(height, batter, 0.0).normalize().to_array();
        // Fold Crystal's two 16px directional slope strips onto the vertical
        // walls. Depth advances through the source drawing one pixel row at
        // a time, while height crosses the complete 16px strip. This is the
        // reference mesher's native-band rule applied to the Gen 2 artwork:
        // no plateau tile is repeated or stretched down the cliff.
        append_quad(
            &mut mesh.textured,
            [
                [lx0 - batter, 0.0, z0],
                [lx0, height, z0],
                [lx1, height, z1],
                [lx1 - batter, 0.0, z1],
            ],
            west_normal,
            [
                uv(0, row),
                uv(slope_pixels, row),
                uv(slope_pixels, row + 1),
                uv(0, row + 1),
            ],
            [0.78, 0.78, 0.78, 1.0],
        );
        append_quad(
            &mut mesh.textured,
            [
                [rx0 + batter, 0.0, z0],
                [rx1 + batter, 0.0, z1],
                [rx1, height, z1],
                [rx0, height, z0],
            ],
            east_normal,
            [
                uv(width, row),
                uv(width, row + 1),
                uv(width - slope_pixels, row + 1),
                uv(width - slope_pixels, row),
            ],
            [0.86, 0.86, 0.86, 1.0],
        );

        if row == 0 {
            append_quad(
                &mut mesh.textured,
                [
                    [rx0 + batter, 0.0, z0 - batter],
                    [rx0, height, z0],
                    [lx0, height, z0],
                    [lx0 - batter, 0.0, z0 - batter],
                ],
                [0.0, 0.0, -1.0],
                [
                    uv(width, slope_pixels),
                    uv(width, 0),
                    uv(0, 0),
                    uv(0, slope_pixels),
                ],
                [0.68, 0.68, 0.68, 1.0],
            );
        }
    }
}

/// Chooses one authored facade texel to carry through a building side.
///
/// The silhouette's nearest occupied pixel is normally its black outline.
/// Extruding that single pixel through the complete footprint makes the side
/// an unreadable black sheet. Use the most common non-background course in
/// this source row, then choose its nearest occurrence from the requested
/// edge. Horizontal siding, brick, eaves, and base bands therefore remain
/// continuous without copying windows or doors around the corner.
fn facade_side_course_x(
    inside: &[bool],
    luminance: &[u16],
    width: usize,
    row: usize,
    darkest: u16,
    from_east: bool,
) -> usize {
    let start = row * width;
    let mut counts = HashMap::<u16, usize>::new();
    for x in 0..width {
        let value = luminance[start + x];
        if inside[start + x] && value > darkest {
            *counts.entry(value).or_default() += 1;
        }
    }
    let dominant = counts
        .into_iter()
        .max_by_key(|(value, count)| (*count, *value))
        .map(|(value, _)| value);
    let fallback = if from_east { width - 1 } else { 0 };
    let Some(dominant) = dominant else {
        return fallback;
    };
    if from_east {
        (0..width)
            .rev()
            .find(|&x| inside[start + x] && luminance[start + x] == dominant)
            .unwrap_or(fallback)
    } else {
        (0..width)
            .find(|&x| inside[start + x] && luminance[start + x] == dominant)
            .unwrap_or(fallback)
    }
}

fn common_flat_ground_outside(
    cells: &[&VisualTile],
    shapes: &[CellShape],
    geometry: &GridGeometry,
    placement: BuildingPlacement,
) -> Option<usize> {
    let mut votes: HashMap<u16, (usize, usize)> = HashMap::new();
    for (index, (tile, shape)) in cells.iter().zip(shapes).enumerate() {
        let column = index % geometry.width;
        let row = index / geometry.width;
        let inside_building = column >= placement.column
            && column < placement.column + placement.width
            && row >= placement.row
            && row < placement.row + placement.height;
        if inside_building || !matches!(shape, CellShape::Flat) {
            continue;
        }
        let vote = votes.entry(tile.source.tile_index).or_insert((0, index));
        vote.0 += 1;
        if (tile.row, tile.column) < (cells[vote.1].row, cells[vote.1].column) {
            vote.1 = index;
        }
    }
    votes
        .into_iter()
        .max_by_key(|(tile_index, (count, _))| (*count, std::cmp::Reverse(*tile_index)))
        .map(|(_, (_, index))| index)
}

fn facade_recess_mask(
    inside: &[bool],
    luminance: &[u16],
    width: usize,
    height: usize,
    facade_start: usize,
    darkest: u16,
) -> Vec<bool> {
    const MAX_PANE_EXTENT: usize = 24;
    let mut recessed = vec![false; width * height];
    let mut seen = vec![false; width * height];
    for start_y in facade_start..height {
        for start_x in 0..width {
            let start = start_y * width + start_x;
            if seen[start] || !inside[start] || luminance[start] == darkest {
                continue;
            }
            let mut queue = VecDeque::from([start]);
            let mut component = Vec::new();
            let (mut min_x, mut max_x, mut min_y, mut max_y) = (start_x, start_x, start_y, start_y);
            seen[start] = true;
            while let Some(index) = queue.pop_front() {
                component.push(index);
                let x = index % width;
                let y = index / width;
                min_x = min_x.min(x);
                max_x = max_x.max(x);
                min_y = min_y.min(y);
                max_y = max_y.max(y);
                for (nx, ny) in [
                    (x.wrapping_sub(1), y),
                    (x + 1, y),
                    (x, y.wrapping_sub(1)),
                    (x, y + 1),
                ] {
                    if nx >= width || ny < facade_start || ny >= height {
                        continue;
                    }
                    let neighbor = ny * width + nx;
                    if !seen[neighbor] && inside[neighbor] && luminance[neighbor] != darkest {
                        seen[neighbor] = true;
                        queue.push_back(neighbor);
                    }
                }
            }
            if max_x - min_x < MAX_PANE_EXTENT && max_y - min_y < MAX_PANE_EXTENT {
                for index in component {
                    recessed[index] = true;
                }
            }
        }
    }
    recessed
}

fn roof_slab_height(
    wall_height: f32,
    slab_pixels: usize,
    silhouette_inset: usize,
    pixel_size: f32,
) -> f32 {
    wall_height + slab_pixels.saturating_sub(silhouette_inset) as f32 * pixel_size
}

fn building_facade_plane_z(building_z0: f32, pixel_height: usize, pixel_z_size: f32) -> f32 {
    building_z0 + pixel_height as f32 * pixel_z_size
}

#[allow(clippy::too_many_arguments)]
fn append_plan_shaped_roof(
    textured: &mut SurfaceMeshData,
    solid: &mut SurfaceMeshData,
    inside: &[bool],
    geometry: &GridGeometry,
    placement: BuildingPlacement,
    roof_pixels: usize,
    roof_depth_pixels: usize,
    building_x0: f32,
    roof_back_z: f32,
    wall_height: f32,
    pixel_x_size: f32,
    pixel_z_size: f32,
) {
    let width = placement.width * SOURCE_TILE_PIXELS;
    if width == 0 || roof_pixels == 0 || roof_depth_pixels == 0 {
        return;
    }

    // The checkerboard end caps in Kanto's drawing are lateral roof slopes,
    // not a footprint that narrows toward the back. Measure the silhouette
    // across X, as the reference voxelizer does, then interpolate adjacent
    // pixel columns into continuous sloped quads. This preserves every roof
    // texel while avoiding both a staircase profile and a stretched side.
    let profile = measured_roof_profile(inside, width, roof_pixels);
    let cell_height: Vec<_> = profile
        .iter()
        .map(|&inset| roof_slab_height(wall_height, roof_pixels.min(4), inset, pixel_z_size))
        .collect();
    let vertex_height = |x: usize| {
        if x == 0 {
            cell_height[0]
        } else if x == width {
            cell_height[width - 1]
        } else {
            (cell_height[x - 1] + cell_height[x]) * 0.5
        }
    };

    for depth in 0..roof_depth_pixels {
        let source_row = roof_source_row(depth, roof_depth_pixels, roof_pixels);
        let z0 = roof_back_z + depth as f32 * pixel_z_size;
        let z1 = z0 + pixel_z_size;
        for x in 0..width {
            if profile[x] >= roof_pixels {
                continue;
            }
            let x0 = building_x0 + x as f32 * pixel_x_size;
            let x1 = x0 + pixel_x_size;
            let left_height = vertex_height(x);
            let right_height = vertex_height(x + 1);
            append_quad(
                textured,
                [
                    [x0, left_height, z0],
                    [x0, left_height, z1],
                    [x1, right_height, z1],
                    [x1, right_height, z0],
                ],
                Vec3::new(left_height - right_height, pixel_x_size, 0.0)
                    .normalize_or_zero()
                    .to_array(),
                source_pixel_uv(geometry, placement, x, source_row, false),
                [0.95, 0.95, 0.95, 1.0],
            );
        }
    }

    for (z, direction, normal) in [
        (roof_back_z, Direction::North, [0.0, 0.0, -1.0]),
        (
            roof_back_z + roof_depth_pixels as f32 * pixel_z_size,
            Direction::South,
            [0.0, 0.0, 1.0],
        ),
    ] {
        for x in 0..width {
            if profile[x] >= roof_pixels {
                continue;
            }
            let x0 = building_x0 + x as f32 * pixel_x_size;
            let x1 = x0 + pixel_x_size;
            let positions = if matches!(direction, Direction::South) {
                [
                    [x1, wall_height, z],
                    [x1, vertex_height(x + 1), z],
                    [x0, vertex_height(x), z],
                    [x0, wall_height, z],
                ]
            } else {
                [
                    [x0, wall_height, z],
                    [x0, vertex_height(x), z],
                    [x1, vertex_height(x + 1), z],
                    [x1, wall_height, z],
                ]
            };
            append_solid_quad(
                solid,
                positions,
                normal,
                solid_color(SolidKind::Building, direction),
            );
        }
    }

    let west_height = vertex_height(0);
    let east_height = vertex_height(width);
    append_solid_quad(
        solid,
        [
            [building_x0, wall_height, roof_back_z],
            [
                building_x0,
                wall_height,
                roof_back_z + roof_depth_pixels as f32 * pixel_z_size,
            ],
            [
                building_x0,
                west_height,
                roof_back_z + roof_depth_pixels as f32 * pixel_z_size,
            ],
            [building_x0, west_height, roof_back_z],
        ],
        [-1.0, 0.0, 0.0],
        solid_color(SolidKind::Building, Direction::West),
    );
    let east_x = building_x0 + width as f32 * pixel_x_size;
    append_solid_quad(
        solid,
        [
            [east_x, wall_height, roof_back_z],
            [east_x, east_height, roof_back_z],
            [
                east_x,
                east_height,
                roof_back_z + roof_depth_pixels as f32 * pixel_z_size,
            ],
            [
                east_x,
                wall_height,
                roof_back_z + roof_depth_pixels as f32 * pixel_z_size,
            ],
        ],
        [1.0, 0.0, 0.0],
        solid_color(SolidKind::Building, Direction::East),
    );
}

fn measured_roof_profile(inside: &[bool], width: usize, roof_rows: usize) -> Vec<usize> {
    let raw: Vec<_> = (0..width)
        .map(|x| {
            (0..roof_rows)
                .find(|&y| inside[y * width + x])
                .unwrap_or(roof_rows)
        })
        .collect();
    let mut filtered = raw.clone();
    for (x, top) in filtered.iter_mut().enumerate() {
        let start = x.saturating_sub(2);
        let end = (x + 3).min(width);
        let mut neighborhood: Vec<_> = raw[start..end]
            .iter()
            .copied()
            .filter(|&value| value < roof_rows)
            .collect();
        if neighborhood.len() >= 3 {
            neighborhood.sort_unstable();
            *top = neighborhood[neighborhood.len() / 2];
        }
    }
    filtered
}

fn gabled_roof_height(wall_height: f32, rise: f32, depth: f32, total_depth: f32) -> f32 {
    let half_depth = (total_depth * 0.5).max(f32::EPSILON);
    let distance_from_ridge = (depth - half_depth).abs();
    wall_height + rise * (1.0 - distance_from_ridge / half_depth).clamp(0.0, 1.0)
}

fn roof_source_row(depth: usize, total_depth: usize, source_rows: usize) -> usize {
    debug_assert!(source_rows > 0);
    let rim = 4.min(source_rows / 2);
    let from_front = total_depth - 1 - depth;
    if depth < rim {
        return depth;
    }
    if from_front < rim {
        return source_rows - 1 - from_front;
    }
    let cycle_start = rim;
    let cycle_len = source_rows.saturating_sub(rim * 2).max(1);
    cycle_start + (depth - rim) % cycle_len
}

fn source_pixel_uv(
    geometry: &GridGeometry,
    placement: BuildingPlacement,
    pixel_x: usize,
    pixel_y: usize,
    upright: bool,
) -> [[f32; 2]; 4] {
    let column = placement.column + pixel_x / SOURCE_TILE_PIXELS;
    let row = placement.row + pixel_y / SOURCE_TILE_PIXELS;
    let local_x = pixel_x % SOURCE_TILE_PIXELS;
    let local_y = pixel_y % SOURCE_TILE_PIXELS;
    let (tile_u0, tile_u1, tile_v0, tile_v1) = geometry.uv(column, row);
    let u0 = lerp_pixel(tile_u0, tile_u1, local_x);
    let u1 = lerp_pixel(tile_u0, tile_u1, local_x + 1);
    let v0 = lerp_pixel(tile_v0, tile_v1, local_y);
    let v1 = lerp_pixel(tile_v0, tile_v1, local_y + 1);
    if upright {
        [[u1, v1], [u1, v0], [u0, v0], [u0, v1]]
    } else {
        [[u0, v0], [u0, v1], [u1, v1], [u1, v0]]
    }
}

#[derive(Clone, Copy)]
struct GridGeometry {
    width: usize,
    height: usize,
    tile_width: f32,
    tile_height: f32,
    origin_x: f32,
    origin_z: f32,
}

impl GridGeometry {
    fn bounds(self, column: usize, row: usize) -> (f32, f32, f32, f32) {
        let x0 = self.origin_x + column as f32 * self.tile_width;
        let z0 = self.origin_z + row as f32 * self.tile_height;
        (x0, x0 + self.tile_width, z0, z0 + self.tile_height)
    }

    fn uv(self, column: usize, row: usize) -> (f32, f32, f32, f32) {
        (
            column as f32 / self.width as f32,
            (column + 1) as f32 / self.width as f32,
            row as f32 / self.height as f32,
            (row + 1) as f32 / self.height as f32,
        )
    }
}

#[allow(clippy::too_many_arguments)]
fn append_textured_cell(
    mesh: &mut TerrainMeshData,
    geometry: &GridGeometry,
    cells: &[&VisualTile],
    shapes: &[CellShape],
    grounds: &GroundSamples,
    bank_runs: &[Option<BankColumnRun>],
    column: usize,
    row: usize,
    index: usize,
    images: Option<&TerrainImageSamples>,
) -> Result<(), TerrainMeshError> {
    let (x0, x1, z0, z1) = geometry.bounds(column, row);
    let bank_bounds = [x0, x1, z0, z1];
    if let Some(run) = bank_runs[index] {
        if let CellShape::LedgeBand { top_tile_index, .. } = shapes[index] {
            let surface_height = shapes[index].surface_height(geometry.tile_height);
            let source = authored_metatile_cell(cells, index, top_tile_index)
                .or_else(|| {
                    authored_surface_cell(
                        cells,
                        shapes,
                        top_tile_index,
                        None,
                        surface_height,
                        geometry.tile_height,
                    )
                })
                .unwrap_or(index);
            append_top_shaded(
                &mut mesh.textured,
                bank_bounds,
                surface_height,
                geometry.uv(source % geometry.width, source / geometry.width),
                BANK_TOP_SHADE,
            );
            return Ok(());
        }
        // The connected Johto mountain family already classifies every
        // authored edge cell as a directional LedgeBand above. What remains
        // is genuine plateau art and must stay at its original grid cell.
        // Recycling the first two rows of the bank run paints cliff openings
        // repeatedly across the cap.
        if cells[index].source.tileset_id.as_ref() == "johto"
            && (0x68..=0x73).contains(&cells[index].source.metatile_id)
        {
            append_top_shaded(
                &mut mesh.textured,
                bank_bounds,
                shapes[index].surface_height(geometry.tile_height),
                geometry.uv(column, row),
                BANK_TOP_SHADE,
            );
            return Ok(());
        }
        // `$0a` is one complete 4x4 rock-platform drawing. Preserve every
        // authored cap cell exactly once; the generic bank-top path repeats a
        // two-row course and turns this drawing into stripes.
        if matches!(
            cells[index].source.tileset_id.as_ref(),
            "johto" | "johto_modern"
        ) && cells[index].source.metatile_id == 0x0a
        {
            let corner_clips = rock_platform_corner_clips(cells, shapes, geometry, column, row);
            append_rock_platform_top(
                &mut mesh.textured,
                bank_bounds,
                shapes[index].surface_height(geometry.tile_height),
                geometry.uv(column, row),
                cells[index].source.subtile_column,
                cells[index].source.subtile_row,
                corner_clips,
                BANK_TOP_SHADE,
            );
            return Ok(());
        }
        // Kanto's cave-mound cap mixes plateau, directional slope, and talus
        // art in the same six blocks. Only $01/$11 depict the plateau. Keep
        // those exact cells where available and use a local $11 cell for a
        // folded slope's vacated cap; never cycle the front courses northward
        // across the whole mound.
        if cells[index].source.tileset_id.as_ref() == "kanto"
            && matches!(
                cells[index].source.metatile_id,
                0x3e | 0x3f | 0x3b | 0x24 | 0x06 | 0x25
            )
            && shapes[index].surface_height(geometry.tile_height) >= 16.0
        {
            let source = if matches!(cells[index].source.tile_index, 0x01 | 0x11) {
                index
            } else {
                authored_metatile_cell(cells, index, 0x11).unwrap_or(index)
            };
            append_top_shaded(
                &mut mesh.textured,
                bank_bounds,
                shapes[index].surface_height(geometry.tile_height),
                geometry.uv(source % geometry.width, source / geometry.width),
                BANK_TOP_SHADE,
            );
            return Ok(());
        }
        let extent = run.front - run.north + 1;
        let repeat = extent.min(2);
        let source_row = run.north + (row - run.north) % repeat;
        let source = source_row * geometry.width + column;
        append_top_shaded(
            &mut mesh.textured,
            bank_bounds,
            shapes[index].surface_height(geometry.tile_height),
            geometry.uv(source % geometry.width, source / geometry.width),
            BANK_TOP_SHADE,
        );
        return Ok(());
    }
    match shapes[index] {
        CellShape::RaisedTop {
            solid: SolidKind::Bank,
            ..
        } => {
            append_top(
                &mut mesh.textured,
                bank_bounds,
                shapes[index].surface_height(geometry.tile_height),
                geometry.uv(column, row),
            );
        }
        CellShape::Flat
        | CellShape::Water
        | CellShape::PlaneAt { .. }
        | CellShape::RaisedTop { .. } => {
            let uv = cave_pool_uv(cells[index], geometry.uv(column, row));
            append_top(
                &mut mesh.textured,
                [x0, x1, z0, z1],
                shapes[index].surface_height(geometry.tile_height),
                uv,
            );
        }
        CellShape::RampNorth {
            north_height,
            south_height,
        } => {
            let scale = geometry.tile_height / SOURCE_TILE_HEIGHT;
            let north_height = north_height * scale;
            let south_height = south_height * scale;
            let (u0, u1, v0, v1) = geometry.uv(column, row);
            let normal = Vec3::new(0.0, geometry.tile_height, north_height - south_height)
                .normalize()
                .to_array();
            append_quad(
                &mut mesh.textured,
                [
                    [x0, south_height, z1],
                    [x0, north_height, z0],
                    [x1, north_height, z0],
                    [x1, south_height, z1],
                ],
                normal,
                [[u0, v1], [u0, v0], [u1, v0], [u1, v1]],
                BANK_TOP_SHADE,
            );
        }
        CellShape::RampEast {
            west_height,
            east_height,
        } => {
            let scale = geometry.tile_height / SOURCE_TILE_HEIGHT;
            let west_height = west_height * scale;
            let east_height = east_height * scale;
            let top_source = if cells[index].source.tileset_id.as_ref() == "johto"
                && cells[index].source.metatile_id == 0x57
            {
                authored_metatile_cell(cells, index, 0x05).unwrap_or(index)
            } else {
                index
            };
            let (u0, u1, v0, v1) =
                geometry.uv(top_source % geometry.width, top_source / geometry.width);
            let normal = Vec3::new(west_height - east_height, geometry.tile_width, 0.0)
                .normalize()
                .to_array();
            // The southward rise is applied after this east/west taper.
            // A single quad gives that composed surface a diagonal valley;
            // subdivisions keep the end joined to the adjoining bank rows.
            let subdivisions = if cells[index].source.tileset_id.as_ref() == "johto"
                && cells[index].source.metatile_id == 0x57
            {
                4
            } else {
                1
            };
            for z in 0..subdivisions {
                for x in 0..subdivisions {
                    let point = |ix: usize, iz: usize| {
                        let tx = ix as f32 / subdivisions as f32;
                        let tz = iz as f32 / subdivisions as f32;
                        (
                            [
                                x0 + (x1 - x0) * tx,
                                west_height + (east_height - west_height) * tx,
                                z0 + (z1 - z0) * tz,
                            ],
                            [u0 + (u1 - u0) * tx, v0 + (v1 - v0) * tz],
                        )
                    };
                    let corners = [
                        point(x, z + 1),
                        point(x + 1, z + 1),
                        point(x + 1, z),
                        point(x, z),
                    ];
                    append_quad(
                        &mut mesh.textured,
                        corners.map(|p| p.0),
                        normal,
                        corners.map(|p| p.1),
                        BANK_TOP_SHADE,
                    );
                }
            }
        }
        CellShape::Waterfall => {
            let replacement = grounds
                .waterfall
                .ok_or(TerrainMeshError::MissingGroundSample {
                    column: column as u32,
                    row: row as u32,
                    tile_index: 0x14,
                })?;
            append_top(
                &mut mesh.textured,
                [x0, x1, z0, z1],
                shapes[index].surface_height(geometry.tile_height),
                geometry.uv(replacement % geometry.width, replacement / geometry.width),
            );
        }
        CellShape::ShoreBand => {
            append_top(
                &mut mesh.textured,
                [x0, x1, z0, z1],
                0.0,
                geometry.uv(column, row),
            );
        }
        CellShape::Cutout {
            ground_tile_index,
            solid,
        } => {
            let replacement = grounds
                .ground(ground_tile_index, &cells[index].source)
                .ok_or(TerrainMeshError::MissingGroundSample {
                    column: column as u32,
                    row: row as u32,
                    tile_index: ground_tile_index,
                })?;
            let base_height = shapes[replacement].surface_height(geometry.tile_height);
            append_top(
                &mut mesh.textured,
                [x0, x1, z0, z1],
                base_height,
                geometry.uv(replacement % geometry.width, replacement / geometry.width),
            );
            if let Some(images) = images {
                let removable =
                    decorative_cutout_mask(images, cells[index], cells[replacement], solid)?;
                let depth = upright_depth(solid);
                let middle = upright_plane_z(solid, z0, z1);
                let (u0, u1, v0, v1) = geometry.uv(column, row);
                let (textured, solid_mesh) = if solid == SolidKind::Flower {
                    (&mut mesh.animated_textured, &mut mesh.animated_solid)
                } else {
                    (&mut mesh.textured, &mut mesh.solid)
                };
                append_masked_upright_hull(
                    textured,
                    solid_mesh,
                    &removable,
                    [
                        x0,
                        x1,
                        base_height,
                        base_height + geometry.tile_height,
                        middle + depth * 0.5,
                    ],
                    [u0, u1, v0, v1],
                    solid,
                )?;
            }
        }
        CellShape::Relief {
            height,
            ground_tile_index,
            ..
        } => {
            let replacement =
                grounds
                    .relief(ground_tile_index)
                    .ok_or(TerrainMeshError::MissingGroundSample {
                        column: column as u32,
                        row: row as u32,
                        tile_index: ground_tile_index,
                    })?;
            let base_height = shapes[replacement].surface_height(geometry.tile_height);
            append_top(
                &mut mesh.textured,
                [x0, x1, z0, z1],
                base_height,
                geometry.uv(replacement % geometry.width, replacement / geometry.width),
            );
            if let Some(images) = images {
                append_pixel_relief(
                    mesh,
                    images,
                    cells[index],
                    cells[replacement],
                    [x0, x1, z0, z1],
                    geometry.uv(column, row),
                    base_height,
                    height * geometry.tile_height / SOURCE_TILE_HEIGHT,
                )?;
            }
        }
        CellShape::FloatingRelief {
            height,
            ground_tile_index,
            base_height,
        } => {
            let replacement =
                grounds
                    .relief(ground_tile_index)
                    .ok_or(TerrainMeshError::MissingGroundSample {
                        column: column as u32,
                        row: row as u32,
                        tile_index: ground_tile_index,
                    })?;
            let ground_height = shapes[replacement].surface_height(geometry.tile_height);
            append_top(
                &mut mesh.textured,
                [x0, x1, z0, z1],
                ground_height,
                geometry.uv(replacement % geometry.width, replacement / geometry.width),
            );
            if let Some(images) = images {
                append_pixel_relief(
                    mesh,
                    images,
                    cells[index],
                    cells[replacement],
                    [x0, x1, z0, z1],
                    geometry.uv(column, row),
                    base_height * geometry.tile_height / SOURCE_TILE_HEIGHT,
                    height * geometry.tile_height / SOURCE_TILE_HEIGHT,
                )?;
            }
        }
        CellShape::FacadeBand {
            plane_subtile_row,
            band_from_top,
            band_count,
            ground_tile_index,
            solid,
        } => {
            let replacement = grounds
                .ground(ground_tile_index, &cells[index].source)
                .ok_or(TerrainMeshError::MissingGroundSample {
                    column: column as u32,
                    row: row as u32,
                    tile_index: ground_tile_index,
                })?;
            let base_height = shapes[replacement].surface_height(geometry.tile_height);
            append_top(
                &mut mesh.textured,
                [x0, x1, z0, z1],
                base_height,
                geometry.uv(replacement % geometry.width, replacement / geometry.width),
            );

            let tile = cells[index];
            // The viewport may clip the metatile origin, so this is signed.
            // A facade plane just outside the viewport is still valid geometry.
            let metatile_origin_row = row as isize - tile.source.subtile_row as isize;
            let plane_row = metatile_origin_row + plane_subtile_row as isize;
            let plane_z = geometry.origin_z + plane_row as f32 * geometry.tile_height;
            let band_top = base_height + (band_count - band_from_top) as f32 * geometry.tile_height;
            let band_bottom = band_top - geometry.tile_height;
            let (u0, u1, v0, v1) = geometry.uv(column, row);
            if matches!(
                solid,
                SolidKind::Tree
                    | SolidKind::Rock
                    | SolidKind::FlatCard
                    | SolidKind::Prop
                    | SolidKind::CutTree
                    | SolidKind::Fence
            ) && let Some(images) = images
            {
                let removable_ground = grouped_boundary_ground_mask(
                    images,
                    cells,
                    shapes,
                    geometry,
                    column,
                    row,
                    index,
                    cells[replacement],
                )?;
                append_masked_upright_hull(
                    &mut mesh.textured,
                    &mut mesh.solid,
                    &removable_ground,
                    [x0, x1, band_bottom, band_top, plane_z],
                    [u0, u1, v0, v1],
                    solid,
                )?;
            } else {
                append_quad(
                    &mut mesh.textured,
                    [
                        [x1, band_bottom, plane_z],
                        [x1, band_top, plane_z],
                        [x0, band_top, plane_z],
                        [x0, band_bottom, plane_z],
                    ],
                    [0.0, 0.0, 1.0],
                    [[u1, v1], [u1, v0], [u0, v0], [u0, v1]],
                    TEXTURED_SHADE,
                );
            }
        }
        CellShape::LedgeBand { .. } => unreachable!("bank runs are emitted before cell matching"),
    }
    Ok(())
}

fn authored_metatile_cell(cells: &[&VisualTile], index: usize, tile_index: u16) -> Option<usize> {
    let source = &cells[index].source;
    let origin_column = cells[index].column as i32 - i32::from(source.subtile_column);
    let origin_row = cells[index].row as i32 - i32::from(source.subtile_row);
    cells.iter().position(|candidate| {
        candidate.source.tileset_id == source.tileset_id
            && candidate.source.metatile_id == source.metatile_id
            && candidate.source.tile_index == tile_index
            && candidate.column as i32 - i32::from(candidate.source.subtile_column) == origin_column
            && candidate.row as i32 - i32::from(candidate.source.subtile_row) == origin_row
    })
}

fn casino_stool_placements(
    cells: &[&VisualTile],
    geometry: &GridGeometry,
) -> Vec<CasinoStoolPlacement> {
    let mut placements = Vec::new();
    for (index, tile) in cells.iter().enumerate() {
        let source = &tile.source;
        let is_origin = source.tileset_id.as_ref() == "game_corner"
            && ((source.metatile_id == 0x05 && source.subtile_column == 2)
                || (source.metatile_id == 0x06 && source.subtile_column == 0))
            && matches!(source.subtile_row, 0 | 2);
        if !is_origin {
            continue;
        }
        let column = index % geometry.width;
        let row = index / geometry.width;
        if column + 1 >= geometry.width || row + 1 >= geometry.height {
            continue;
        }
        let expected = [[0x0a, 0x0b], [0x1a, 0x1b]];
        let complete = (0..2).all(|dy| {
            (0..2).all(|dx| {
                let candidate = cells[(row + dy) * geometry.width + column + dx];
                candidate.source.tileset_id.as_ref() == "game_corner"
                    && candidate.source.metatile_id == source.metatile_id
                    && candidate.source.tile_index == expected[dy][dx]
            })
        });
        if complete {
            placements.push(CasinoStoolPlacement { column, row });
        }
    }
    placements
}

#[allow(clippy::too_many_arguments)]
fn append_casino_stool(
    mesh: &mut TerrainMeshData,
    images: &TerrainImageSamples,
    cells: &[&VisualTile],
    shapes: &[CellShape],
    geometry: &GridGeometry,
    placement: CasinoStoolPlacement,
    claimed: &mut [bool],
) -> Result<(), TerrainMeshError> {
    append_grouped_tree(
        mesh,
        images,
        cells,
        shapes,
        geometry,
        TreePlacement {
            column: placement.column,
            row: placement.row,
            width: 2,
            height: 2,
            ground_tile_index: 0x01,
            ground_metatile_id: None,
            base_height: 0.0,
            rounded: false,
            outline_mask: true,
            remove_all_ground: false,
            card_thickness: 0.0,
        },
        claimed,
    )
}

#[allow(clippy::too_many_arguments)]
fn append_house_furniture(
    mesh: &mut TerrainMeshData,
    images: &TerrainImageSamples,
    cells: &[&VisualTile],
    shapes: &[CellShape],
    geometry: &GridGeometry,
    placement: HouseFurniturePlacement,
    claimed: &mut [bool],
) -> Result<(), TerrainMeshError> {
    if mesh.footing_heights.len() < cells.len() {
        mesh.footing_heights.resize(cells.len(), 0.0);
    }
    let ground_index = authored_surface_cell(
        cells,
        shapes,
        crate::house::HOUSE_FLOOR_TILE,
        None,
        0.0,
        geometry.tile_height,
    )
    .ok_or(TerrainMeshError::MissingGroundSample {
        column: placement.column as u32,
        row: placement.row as u32,
        tile_index: crate::house::HOUSE_FLOOR_TILE,
    })?;
    let top_height = placement.kind.height() * geometry.tile_height / SOURCE_TILE_HEIGHT;
    for local_row in 0..2 {
        for local_column in 0..2 {
            let column = placement.column + local_column;
            let row = placement.row + local_row;
            let index = row * geometry.width + column;
            claimed[index] = true;
            mesh.footing_heights[index] = top_height;
            let (x0, x1, z0, z1) = geometry.bounds(column, row);
            append_top(
                &mut mesh.textured,
                [x0, x1, z0, z1],
                0.0,
                geometry.uv(ground_index % geometry.width, ground_index / geometry.width),
            );
        }
    }

    let x0 = geometry.origin_x + placement.column as f32 * geometry.tile_width;
    let z0 = geometry.origin_z + placement.row as f32 * geometry.tile_height;
    let pixel_x = geometry.tile_width / SOURCE_TILE_PIXELS as f32;
    let pixel_z = geometry.tile_height / SOURCE_TILE_PIXELS as f32;
    let ground = tile_rgba(images, cells[ground_index])?;
    let source_pixel =
        |x: usize, y: usize| -> Result<(&VisualTile, usize, usize), TerrainMeshError> {
            let column = placement.column + x / SOURCE_TILE_PIXELS;
            let row = placement.row + y / SOURCE_TILE_PIXELS;
            Ok((
                cells[row * geometry.width + column],
                x % SOURCE_TILE_PIXELS,
                y % SOURCE_TILE_PIXELS,
            ))
        };
    let uv_pixel = |x: usize, y: usize| {
        let column = placement.column + x / SOURCE_TILE_PIXELS;
        let row = placement.row + y / SOURCE_TILE_PIXELS;
        let (u0, u1, v0, v1) = geometry.uv(column, row);
        let px = x % SOURCE_TILE_PIXELS;
        let py = y % SOURCE_TILE_PIXELS;
        [
            lerp_pixel(u0, u1, px),
            lerp_pixel(u0, u1, px + 1),
            lerp_pixel(v0, v1, py),
            lerp_pixel(v0, v1, py + 1),
        ]
    };

    let mut floor_candidates = vec![false; 16 * 16];
    for y in 0..16 {
        for x in 0..16 {
            let (tile, px, py) = source_pixel(x, y)?;
            floor_candidates[y * 16 + x] = pixels_equal(tile_rgba(images, tile)?, ground, px, py);
        }
    }
    let removable_floor = boundary_connected_mask(16, 16, &floor_candidates);

    // The authored stool is a small round seat painted over room floor, not
    // a 16x16 solid cube. As in the reference mod, rows 5..10 form a shallow
    // lid and rows 11..15 fold once into its front/legs. Pixel-level ground
    // rejection keeps the gaps between the legs open.
    for depth_pixel in 0..11 {
        let source_y = 5 + depth_pixel * 6 / 11;
        for source_x in 2..14 {
            if removable_floor[source_y * 16 + source_x] {
                continue;
            }
            let [u0, u1, v0, v1] = uv_pixel(source_x, source_y);
            let wx0 = x0 + source_x as f32 * pixel_x;
            let wx1 = wx0 + pixel_x;
            let wz0 = z0 + (3 + depth_pixel) as f32 * pixel_z;
            let wz1 = wz0 + pixel_z;
            append_quad(
                &mut mesh.textured,
                [
                    [wx0, top_height, wz0],
                    [wx0, top_height, wz1],
                    [wx1, top_height, wz1],
                    [wx1, top_height, wz0],
                ],
                [0.0, 1.0, 0.0],
                [[u0, v0], [u0, v1], [u1, v1], [u1, v0]],
                TEXTURED_SHADE,
            );
        }
    }
    // Preserve the authored leg silhouette on two shallow supports. A single
    // front plane vanishes edge-on and leaves the seat unsupported from behind.
    for source_y in 11..16 {
        for source_x in 2..14 {
            if removable_floor[source_y * 16 + source_x] {
                continue;
            }
            let [u0, u1, v0, v1] = uv_pixel(source_x, source_y);
            let x0 = x0 + source_x as f32 * pixel_x;
            let x1 = x0 + pixel_x;
            let y1 = (16 - source_y) as f32 * pixel_z;
            let y0 = y1 - pixel_z;
            for (near, far) in [(3.0, 5.0), (12.0, 14.0)] {
                let z0 = z0 + near * pixel_z;
                let z1 = z0 + (far - near) * pixel_z;
                for (vertices, normal) in [
                    (
                        [[x1, y0, z1], [x1, y1, z1], [x0, y1, z1], [x0, y0, z1]],
                        [0.0, 0.0, 1.0],
                    ),
                    (
                        [[x0, y0, z0], [x0, y1, z0], [x1, y1, z0], [x1, y0, z0]],
                        [0.0, 0.0, -1.0],
                    ),
                    (
                        [[x0, y0, z1], [x0, y1, z1], [x0, y1, z0], [x0, y0, z0]],
                        [-1.0, 0.0, 0.0],
                    ),
                    (
                        [[x1, y0, z0], [x1, y1, z0], [x1, y1, z1], [x1, y0, z1]],
                        [1.0, 0.0, 0.0],
                    ),
                ] {
                    append_quad(
                        &mut mesh.textured,
                        vertices,
                        normal,
                        [[u1, v1], [u1, v0], [u0, v0], [u0, v1]],
                        TEXTURED_SHADE,
                    );
                }
            }
        }
    }

    Ok(())
}

fn append_house_table(
    mesh: &mut TerrainMeshData,
    cells: &[&VisualTile],
    shapes: &[CellShape],
    geometry: &GridGeometry,
    placement: HouseTablePlacement,
    claimed: &mut [bool],
) -> Result<(), TerrainMeshError> {
    if mesh.footing_heights.len() < cells.len() {
        mesh.footing_heights.resize(cells.len(), 0.0);
    }
    let ground_index = authored_surface_cell(
        cells,
        shapes,
        placement.ground_tile_index,
        None,
        0.0,
        geometry.tile_height,
    )
    .or_else(|| {
        (cells[placement.row * geometry.width + placement.column]
            .source
            .tileset_id
            .as_ref()
            == "traditional_house")
            .then(|| {
                shapes
                    .iter()
                    .enumerate()
                    .filter(|(_, shape)| {
                        matches!(shape, CellShape::Flat)
                            && shape.surface_height(geometry.tile_height).abs() < f32::EPSILON
                    })
                    .min_by_key(|(index, _)| {
                        let column = *index % geometry.width;
                        let row = *index / geometry.width;
                        (
                            column.abs_diff(placement.column),
                            row.abs_diff(placement.row),
                        )
                    })
                    .map(|(index, _)| index)
            })
            .flatten()
    })
    .ok_or(TerrainMeshError::MissingGroundSample {
        column: placement.column as u32,
        row: placement.row as u32,
        tile_index: placement.ground_tile_index,
    })?;
    let height = placement.height_pixels * geometry.tile_height / SOURCE_TILE_HEIGHT;
    let ground_uv = geometry.uv(ground_index % geometry.width, ground_index / geometry.width);
    for local_row in 0..4 {
        for local_column in 0..4 {
            let column = placement.column + local_column;
            let row = placement.row + local_row;
            let index = row * geometry.width + column;
            claimed[index] = true;
            mesh.footing_heights[index] = height;
            let (x0, x1, z0, z1) = geometry.bounds(column, row);
            append_top(&mut mesh.textured, [x0, x1, z0, z1], 0.0, ground_uv);
            let (u0, u1, v0, v1) = geometry.uv(column, row);
            if local_row < 3 {
                append_top(
                    &mut mesh.textured,
                    [x0, x1, z0, z1],
                    height,
                    (u0, u1, v0, v1),
                );
            } else {
                let top_v1 = lerp_pixel(v0, v1, 4);
                append_top(
                    &mut mesh.textured,
                    [x0, x1, z0, z0 + geometry.tile_height * 0.5],
                    height,
                    (u0, u1, v0, top_v1),
                );
            }
        }
    }

    let x0 = geometry.origin_x + placement.column as f32 * geometry.tile_width;
    let x1 = x0 + 4.0 * geometry.tile_width;
    let z0 = geometry.origin_z + placement.row as f32 * geometry.tile_height;
    let front_z = z0 + 3.5 * geometry.tile_height;
    for local_column in 0..4 {
        let column = placement.column + local_column;
        let segment_x0 = x0 + local_column as f32 * geometry.tile_width;
        let segment_x1 = segment_x0 + geometry.tile_width;
        let (u0, u1, v0, v1) = geometry.uv(column, placement.row + 3);
        let facade_v0 = lerp_pixel(v0, v1, 4);
        append_quad(
            &mut mesh.textured,
            [
                [segment_x1, 0.0, front_z],
                [segment_x1, height, front_z],
                [segment_x0, height, front_z],
                [segment_x0, 0.0, front_z],
            ],
            [0.0, 0.0, 1.0],
            [[u1, v1], [u1, facade_v0], [u0, facade_v0], [u0, v1]],
            TEXTURED_SHADE,
        );
    }
    for local_row in 0..4 {
        let segment_z0 = z0 + local_row as f32 * geometry.tile_height;
        let segment_z1 = if local_row == 3 {
            front_z
        } else {
            segment_z0 + geometry.tile_height
        };
        let (west_u0, west_u1, v0, v1) = geometry.uv(placement.column, placement.row + local_row);
        let source_v1 = if local_row == 3 {
            lerp_pixel(v0, v1, 4)
        } else {
            v1
        };
        append_quad(
            &mut mesh.textured,
            [
                [x0, 0.0, segment_z1],
                [x0, height, segment_z1],
                [x0, height, segment_z0],
                [x0, 0.0, segment_z0],
            ],
            [-1.0, 0.0, 0.0],
            [
                [west_u0, source_v1],
                [west_u0, v0],
                [lerp_pixel(west_u0, west_u1, 1), v0],
                [lerp_pixel(west_u0, west_u1, 1), source_v1],
            ],
            TEXTURED_SHADE,
        );
        let (east_u0, east_u1, v0, v1) =
            geometry.uv(placement.column + 3, placement.row + local_row);
        let source_v1 = if local_row == 3 {
            lerp_pixel(v0, v1, 4)
        } else {
            v1
        };
        append_quad(
            &mut mesh.textured,
            [
                [x1, 0.0, segment_z0],
                [x1, height, segment_z0],
                [x1, height, segment_z1],
                [x1, 0.0, segment_z1],
            ],
            [1.0, 0.0, 0.0],
            [
                [east_u1, source_v1],
                [east_u1, v0],
                [lerp_pixel(east_u0, east_u1, SOURCE_TILE_PIXELS - 1), v0],
                [
                    lerp_pixel(east_u0, east_u1, SOURCE_TILE_PIXELS - 1),
                    source_v1,
                ],
            ],
            TEXTURED_SHADE,
        );
    }
    Ok(())
}

fn append_house_bookcase(
    mesh: &mut TerrainMeshData,
    images: &TerrainImageSamples,
    cells: &[&VisualTile],
    shapes: &[CellShape],
    geometry: &GridGeometry,
    placement: TreePlacement,
    claimed: &mut [bool],
) -> Result<(), TerrainMeshError> {
    append_house_bookcase_with_ground(
        mesh,
        images,
        cells,
        shapes,
        geometry,
        placement,
        claimed,
        crate::house::HOUSE_FLOOR_TILE,
    )
}

fn append_traditional_gift_shop_shelf(
    mesh: &mut TerrainMeshData,
    images: &TerrainImageSamples,
    cells: &[&VisualTile],
    shapes: &[CellShape],
    geometry: &GridGeometry,
    placement: TreePlacement,
    claimed: &mut [bool],
) -> Result<(), TerrainMeshError> {
    debug_assert_eq!((placement.width, placement.height), (4, 4));
    let ground_index = authored_surface_cell(
        cells,
        shapes,
        crate::house::TRADITIONAL_HOUSE_FLOOR_TILE,
        None,
        0.0,
        geometry.tile_height,
    )
    .ok_or(TerrainMeshError::MissingGroundSample {
        column: placement.column as u32,
        row: placement.row as u32,
        tile_index: crate::house::TRADITIONAL_HOUSE_FLOOR_TILE,
    })?;
    let ground_uv = geometry.uv(ground_index % geometry.width, ground_index / geometry.width);
    for local_row in 0..4 {
        for local_column in 0..4 {
            let column = placement.column + local_column;
            let row = placement.row + local_row;
            claimed[row * geometry.width + column] = true;
            let (x0, x1, z0, z1) = geometry.bounds(column, row);
            append_top(&mut mesh.textured, [x0, x1, z0, z1], 0.0, ground_uv);
        }
    }

    let height = 16.0 * geometry.tile_height / SOURCE_TILE_HEIGHT;
    let north_z = geometry.origin_z + placement.row as f32 * geometry.tile_height;
    let front_z = north_z + 2.0 * geometry.tile_height;
    for local_row in 0..2 {
        for local_column in 0..4 {
            let column = placement.column + local_column;
            let (x0, x1, z0, z1) = geometry.bounds(column, placement.row + local_row);
            append_top(
                &mut mesh.textured,
                [x0, x1, z0, z1],
                height,
                geometry.uv(column, placement.row + local_row),
            );
        }
    }
    let pixel_width = placement.width * SOURCE_TILE_PIXELS;
    let pixel_height = 2 * SOURCE_TILE_PIXELS;
    let mut inside = vec![false; pixel_width * pixel_height];
    let mut luminance = vec![0_u16; pixel_width * pixel_height];
    for source_y in 0..pixel_height {
        for source_x in 0..pixel_width {
            let column = placement.column + source_x / SOURCE_TILE_PIXELS;
            let row = placement.row + 2 + source_y / SOURCE_TILE_PIXELS;
            let rgba = tile_rgba(images, cells[row * geometry.width + column])?;
            let pixel_x = source_x % SOURCE_TILE_PIXELS;
            let pixel_y = source_y % SOURCE_TILE_PIXELS;
            let offset = (pixel_y * SOURCE_TILE_PIXELS + pixel_x) * 4;
            inside[source_y * pixel_width + source_x] = rgba[offset + 3] != 0;
            luminance[source_y * pixel_width + source_x] = u16::from(rgba[offset]) * 3
                + u16::from(rgba[offset + 1]) * 6
                + u16::from(rgba[offset + 2]);
        }
    }
    let darkest = luminance
        .iter()
        .enumerate()
        .filter_map(|(index, value)| inside[index].then_some(*value))
        .min()
        .unwrap_or(0);
    let recessed = facade_recess_mask(&inside, &luminance, pixel_width, pixel_height, 0, darkest);
    let recess_depth = geometry.tile_height / SOURCE_TILE_HEIGHT;
    for band in 0..2 {
        let top = height - band as f32 * geometry.tile_height;
        for local_column in 0..4 {
            let column = placement.column + local_column;
            let x0 = geometry.origin_x + column as f32 * geometry.tile_width;
            let (u0, u1, v0, v1) = geometry.uv(column, placement.row + 2 + band);
            for pixel_y in 0..SOURCE_TILE_PIXELS {
                let world_top = top - geometry.tile_height * pixel_y as f32 / SOURCE_TILE_HEIGHT;
                let world_bottom =
                    top - geometry.tile_height * (pixel_y + 1) as f32 / SOURCE_TILE_HEIGHT;
                let pv0 = lerp_pixel(v0, v1, pixel_y);
                let pv1 = lerp_pixel(v0, v1, pixel_y + 1);
                for pixel_x in 0..SOURCE_TILE_PIXELS {
                    let source_x = local_column * SOURCE_TILE_PIXELS + pixel_x;
                    let source_y = band * SOURCE_TILE_PIXELS + pixel_y;
                    let world_x0 = x0 + geometry.tile_width * pixel_x as f32 / SOURCE_TILE_HEIGHT;
                    let world_x1 =
                        x0 + geometry.tile_width * (pixel_x + 1) as f32 / SOURCE_TILE_HEIGHT;
                    let pu0 = lerp_pixel(u0, u1, pixel_x);
                    let pu1 = lerp_pixel(u0, u1, pixel_x + 1);
                    let z = front_z
                        - if recessed[source_y * pixel_width + source_x] {
                            recess_depth
                        } else {
                            0.0
                        };
                    append_quad(
                        &mut mesh.textured,
                        [
                            [world_x1, world_bottom, z],
                            [world_x1, world_top, z],
                            [world_x0, world_top, z],
                            [world_x0, world_bottom, z],
                        ],
                        [0.0, 0.0, 1.0],
                        [[pu1, pv1], [pu1, pv0], [pu0, pv0], [pu0, pv1]],
                        TEXTURED_SHADE,
                    );
                }
            }
        }
    }
    let x0 = geometry.origin_x + placement.column as f32 * geometry.tile_width;
    let x1 = x0 + placement.width as f32 * geometry.tile_width;
    append_solid_quad(
        &mut mesh.solid,
        [
            [x0, 0.0, front_z],
            [x0, height, front_z],
            [x0, height, north_z],
            [x0, 0.0, north_z],
        ],
        [-1.0, 0.0, 0.0],
        solid_color(SolidKind::Prop, Direction::West),
    );
    append_solid_quad(
        &mut mesh.solid,
        [
            [x1, 0.0, north_z],
            [x1, height, north_z],
            [x1, height, front_z],
            [x1, 0.0, front_z],
        ],
        [1.0, 0.0, 0.0],
        solid_color(SolidKind::Prop, Direction::East),
    );
    Ok(())
}

#[allow(clippy::too_many_arguments)]
fn append_house_bookcase_with_ground(
    mesh: &mut TerrainMeshData,
    images: &TerrainImageSamples,
    cells: &[&VisualTile],
    shapes: &[CellShape],
    geometry: &GridGeometry,
    placement: TreePlacement,
    claimed: &mut [bool],
    ground_tile_index: u16,
) -> Result<(), TerrainMeshError> {
    let ground_index = authored_surface_cell(
        cells,
        shapes,
        ground_tile_index,
        None,
        0.0,
        geometry.tile_height,
    )
    .ok_or(TerrainMeshError::MissingGroundSample {
        column: placement.column as u32,
        row: placement.row as u32,
        tile_index: ground_tile_index,
    })?;
    let ground_uv = geometry.uv(ground_index % geometry.width, ground_index / geometry.width);
    for local_row in 0..placement.height {
        for local_column in 0..placement.width {
            let column = placement.column + local_column;
            let row = placement.row + local_row;
            claimed[row * geometry.width + column] = true;
            let (x0, x1, z0, z1) = geometry.bounds(column, row);
            append_top(&mut mesh.textured, [x0, x1, z0, z1], 0.0, ground_uv);
        }
    }

    let plane_z =
        geometry.origin_z + (placement.row + placement.height) as f32 * geometry.tile_height;
    let depth = geometry.tile_height;
    let facade_height = 23.0 * geometry.tile_height / SOURCE_TILE_HEIGHT;
    let pixel_width = placement.width * SOURCE_TILE_PIXELS;
    let pixel_height = placement.height * SOURCE_TILE_PIXELS;
    let mut inside = vec![false; pixel_width * pixel_height];
    let mut luminance = vec![0_u16; pixel_width * pixel_height];
    for source_y in 0..pixel_height {
        for source_x in 0..pixel_width {
            let column = placement.column + source_x / SOURCE_TILE_PIXELS;
            let row = placement.row + source_y / SOURCE_TILE_PIXELS;
            let tile = cells[row * geometry.width + column];
            let rgba = tile_rgba(images, tile)?;
            let pixel_x = source_x % SOURCE_TILE_PIXELS;
            let pixel_y = source_y % SOURCE_TILE_PIXELS;
            let offset = (pixel_y * SOURCE_TILE_PIXELS + pixel_x) * 4;
            inside[source_y * pixel_width + source_x] = rgba[offset + 3] != 0;
            luminance[source_y * pixel_width + source_x] = u16::from(rgba[offset]) * 3
                + u16::from(rgba[offset + 1]) * 6
                + u16::from(rgba[offset + 2]);
        }
    }
    let darkest = luminance
        .iter()
        .enumerate()
        .filter_map(|(index, value)| inside[index].then_some(*value))
        .min()
        .unwrap_or(0);
    // As in the reference renderer, only small non-outline components sealed
    // inside the facade are recessed. This leaves the cabinet frame proud
    // while shelf contents and door panels sit one source pixel behind it.
    let recessed = facade_recess_mask(&inside, &luminance, pixel_width, pixel_height, 9, darkest);
    let recess_depth = geometry.tile_height / SOURCE_TILE_HEIGHT;
    for local_column in 0..placement.width {
        let column = placement.column + local_column;
        let x0 = geometry.origin_x + column as f32 * geometry.tile_width;
        let x1 = x0 + geometry.tile_width;
        // Rows 0..=9 are the authored top/depth course. Row 9 is also the
        // cabinet's one-pixel front rim, so it participates in both planes at
        // the fold. Stopping at row 8 made every shared house bookcase one
        // pixel too shallow and erased that corner from the lid.
        for source_y in 0..10 {
            let source_row = placement.row + source_y / SOURCE_TILE_PIXELS;
            let pixel_y = source_y % SOURCE_TILE_PIXELS;
            let (u0, u1, v0, v1) = geometry.uv(column, source_row);
            let sv0 = lerp_pixel(v0, v1, pixel_y);
            let sv1 = lerp_pixel(v0, v1, pixel_y + 1);
            let z0 = plane_z - depth + depth * source_y as f32 / 10.0;
            let z1 = plane_z - depth + depth * (source_y + 1) as f32 / 10.0;
            append_quad(
                &mut mesh.textured,
                [
                    [x0, facade_height, z0],
                    [x0, facade_height, z1],
                    [x1, facade_height, z1],
                    [x1, facade_height, z0],
                ],
                [0.0, 1.0, 0.0],
                [[u0, sv0], [u0, sv1], [u1, sv1], [u1, sv0]],
                TEXTURED_SHADE,
            );
        }
        for source_y in 9..32 {
            let source_row = placement.row + source_y / SOURCE_TILE_PIXELS;
            let pixel_y = source_y % SOURCE_TILE_PIXELS;
            let (u0, u1, v0, v1) = geometry.uv(column, source_row);
            let sv0 = lerp_pixel(v0, v1, pixel_y);
            let sv1 = lerp_pixel(v0, v1, pixel_y + 1);
            let top = (32 - source_y) as f32 * geometry.tile_height / SOURCE_TILE_HEIGHT;
            let bottom = (31 - source_y) as f32 * geometry.tile_height / SOURCE_TILE_HEIGHT;
            let source_x = local_column * SOURCE_TILE_PIXELS;
            let recessed_row = &recessed[source_y * pixel_width + source_x
                ..source_y * pixel_width + source_x + SOURCE_TILE_PIXELS];
            if recessed_row.iter().all(|pixel| !pixel) {
                append_quad(
                    &mut mesh.textured,
                    [
                        [x1, bottom, plane_z],
                        [x1, top, plane_z],
                        [x0, top, plane_z],
                        [x0, bottom, plane_z],
                    ],
                    [0.0, 0.0, 1.0],
                    [[u1, sv1], [u1, sv0], [u0, sv0], [u0, sv1]],
                    TEXTURED_SHADE,
                );
                continue;
            }
            for pixel_x in 0..SOURCE_TILE_PIXELS {
                let world_x0 = x0 + geometry.tile_width * pixel_x as f32 / SOURCE_TILE_HEIGHT;
                let world_x1 = x0 + geometry.tile_width * (pixel_x + 1) as f32 / SOURCE_TILE_HEIGHT;
                let pu0 = lerp_pixel(u0, u1, pixel_x);
                let pu1 = lerp_pixel(u0, u1, pixel_x + 1);
                let is_recessed = recessed_row[pixel_x];
                let front_z = plane_z - if is_recessed { recess_depth } else { 0.0 };
                append_quad(
                    &mut mesh.textured,
                    [
                        [world_x1, bottom, front_z],
                        [world_x1, top, front_z],
                        [world_x0, top, front_z],
                        [world_x0, bottom, front_z],
                    ],
                    [0.0, 0.0, 1.0],
                    [[pu1, sv1], [pu1, sv0], [pu0, sv0], [pu0, sv1]],
                    TEXTURED_SHADE,
                );
            }
        }
    }
    let x0 = geometry.origin_x + placement.column as f32 * geometry.tile_width;
    let x1 = x0 + placement.width as f32 * geometry.tile_width;
    for source_y in 9..32 {
        let source_row = placement.row + source_y / SOURCE_TILE_PIXELS;
        let pixel_y = source_y % SOURCE_TILE_PIXELS;
        let (west_u0, west_u1, west_v0, west_v1) = geometry.uv(placement.column, source_row);
        let (east_u0, east_u1, east_v0, east_v1) =
            geometry.uv(placement.column + placement.width - 1, source_row);
        let west_sv0 = lerp_pixel(west_v0, west_v1, pixel_y);
        let west_sv1 = lerp_pixel(west_v0, west_v1, pixel_y + 1);
        let east_sv0 = lerp_pixel(east_v0, east_v1, pixel_y);
        let east_sv1 = lerp_pixel(east_v0, east_v1, pixel_y + 1);
        let top = (32 - source_y) as f32 * geometry.tile_height / SOURCE_TILE_HEIGHT;
        let bottom = (31 - source_y) as f32 * geometry.tile_height / SOURCE_TILE_HEIGHT;
        append_quad(
            &mut mesh.textured,
            [
                [x0, bottom, plane_z],
                [x0, top, plane_z],
                [x0, top, plane_z - depth],
                [x0, bottom, plane_z - depth],
            ],
            [-1.0, 0.0, 0.0],
            [
                [west_u0, west_sv1],
                [west_u0, west_sv0],
                [lerp_pixel(west_u0, west_u1, 1), west_sv0],
                [lerp_pixel(west_u0, west_u1, 1), west_sv1],
            ],
            TEXTURED_SHADE,
        );
        append_quad(
            &mut mesh.textured,
            [
                [x1, bottom, plane_z - depth],
                [x1, top, plane_z - depth],
                [x1, top, plane_z],
                [x1, bottom, plane_z],
            ],
            [1.0, 0.0, 0.0],
            [
                [
                    lerp_pixel(east_u0, east_u1, SOURCE_TILE_PIXELS - 1),
                    east_sv1,
                ],
                [
                    lerp_pixel(east_u0, east_u1, SOURCE_TILE_PIXELS - 1),
                    east_sv0,
                ],
                [east_u1, east_sv0],
                [east_u1, east_sv1],
            ],
            TEXTURED_SHADE,
        );
    }
    Ok(())
}

#[allow(clippy::too_many_arguments)]
fn append_shallow_top_group(
    mesh: &mut TerrainMeshData,
    cells: &[&VisualTile],
    shapes: &[CellShape],
    geometry: &GridGeometry,
    placement: TreePlacement,
    claimed: &mut [bool],
    ground_tile_index: u16,
    source_height: f32,
) -> Result<(), TerrainMeshError> {
    if mesh.footing_heights.len() < cells.len() {
        mesh.footing_heights.resize(cells.len(), 0.0);
    }
    let ground_index = authored_surface_cell(
        cells,
        shapes,
        ground_tile_index,
        None,
        0.0,
        geometry.tile_height,
    )
    .ok_or(TerrainMeshError::MissingGroundSample {
        column: placement.column as u32,
        row: placement.row as u32,
        tile_index: ground_tile_index,
    })?;
    let height = source_height * geometry.tile_height / SOURCE_TILE_HEIGHT;
    for local_row in 0..placement.height {
        for local_column in 0..placement.width {
            let column = placement.column + local_column;
            let row = placement.row + local_row;
            let index = row * geometry.width + column;
            claimed[index] = true;
            mesh.footing_heights[index] = height;
            let (x0, x1, z0, z1) = geometry.bounds(column, row);
            append_top(
                &mut mesh.textured,
                [x0, x1, z0, z1],
                0.0,
                geometry.uv(ground_index % geometry.width, ground_index / geometry.width),
            );
            append_top(
                &mut mesh.textured,
                [x0, x1, z0, z1],
                height,
                geometry.uv(column, row),
            );
        }
    }

    // A cushion's source art is a top view. Its sides are only the outermost
    // source-pixel strips, never a repeated or stretched recognizable tile.
    let x0 = geometry.origin_x + placement.column as f32 * geometry.tile_width;
    let x1 = x0 + placement.width as f32 * geometry.tile_width;
    let z0 = geometry.origin_z + placement.row as f32 * geometry.tile_height;
    let z1 = z0 + placement.height as f32 * geometry.tile_height;
    for local_column in 0..placement.width {
        let segment_x0 = x0 + local_column as f32 * geometry.tile_width;
        let segment_x1 = segment_x0 + geometry.tile_width;
        let (u0, u1, north_v0, north_v1) =
            geometry.uv(placement.column + local_column, placement.row);
        append_quad(
            &mut mesh.textured,
            [
                [segment_x0, 0.0, z0],
                [segment_x0, height, z0],
                [segment_x1, height, z0],
                [segment_x1, 0.0, z0],
            ],
            [0.0, 0.0, -1.0],
            [
                [u0, lerp_pixel(north_v0, north_v1, 1)],
                [u0, north_v0],
                [u1, north_v0],
                [u1, lerp_pixel(north_v0, north_v1, 1)],
            ],
            TEXTURED_SHADE,
        );
        let (u0, u1, south_v0, south_v1) = geometry.uv(
            placement.column + local_column,
            placement.row + placement.height - 1,
        );
        append_quad(
            &mut mesh.textured,
            [
                [segment_x1, 0.0, z1],
                [segment_x1, height, z1],
                [segment_x0, height, z1],
                [segment_x0, 0.0, z1],
            ],
            [0.0, 0.0, 1.0],
            [
                [u1, south_v1],
                [u1, lerp_pixel(south_v0, south_v1, SOURCE_TILE_PIXELS - 1)],
                [u0, lerp_pixel(south_v0, south_v1, SOURCE_TILE_PIXELS - 1)],
                [u0, south_v1],
            ],
            TEXTURED_SHADE,
        );
    }
    for local_row in 0..placement.height {
        let segment_z0 = z0 + local_row as f32 * geometry.tile_height;
        let segment_z1 = segment_z0 + geometry.tile_height;
        let (west_u0, west_u1, v0, v1) = geometry.uv(placement.column, placement.row + local_row);
        append_quad(
            &mut mesh.textured,
            [
                [x0, 0.0, segment_z1],
                [x0, height, segment_z1],
                [x0, height, segment_z0],
                [x0, 0.0, segment_z0],
            ],
            [-1.0, 0.0, 0.0],
            [
                [west_u0, v1],
                [west_u0, v0],
                [lerp_pixel(west_u0, west_u1, 1), v0],
                [lerp_pixel(west_u0, west_u1, 1), v1],
            ],
            TEXTURED_SHADE,
        );
        let (east_u0, east_u1, v0, v1) = geometry.uv(
            placement.column + placement.width - 1,
            placement.row + local_row,
        );
        append_quad(
            &mut mesh.textured,
            [
                [x1, 0.0, segment_z0],
                [x1, height, segment_z0],
                [x1, height, segment_z1],
                [x1, 0.0, segment_z1],
            ],
            [1.0, 0.0, 0.0],
            [
                [east_u1, v1],
                [east_u1, v0],
                [lerp_pixel(east_u0, east_u1, SOURCE_TILE_PIXELS - 1), v0],
                [lerp_pixel(east_u0, east_u1, SOURCE_TILE_PIXELS - 1), v1],
            ],
            TEXTURED_SHADE,
        );
    }
    Ok(())
}

// Outdoor tile numbers are reused across connected atlas families and bank
// caps. Cutouts need their own flat native ground whenever it is available.
fn source_bound_outdoor_ground(source: &VisualTileSource) -> bool {
    ground_samples::native_slot(source).is_some()
}

fn authored_ground_cell(
    cells: &[&VisualTile],
    shapes: &[CellShape],
    ground_tile_index: u16,
) -> Option<usize> {
    let sample = shapes
        .iter()
        .enumerate()
        .filter(|(index, shape)| {
            matches!(
                shape,
                CellShape::Flat
                    | CellShape::RaisedTop {
                        solid: SolidKind::Bank,
                        ..
                    }
            ) && cells[*index].source.tile_index == ground_tile_index
        })
        // Coordinate order, not DTO order, makes the authored source stable.
        .min_by_key(|(index, _)| (cells[*index].row, cells[*index].column))
        .map(|(index, _)| index);
    if sample.is_none() && std::env::var_os("CRYSTAL_VOXEL_TRACE_GROUND").is_some() {
        eprintln!(
            "authored_ground_cell missing sample: {}",
            std::backtrace::Backtrace::force_capture()
        );
    }
    sample
}

fn append_park_fountain(
    mesh: &mut TerrainMeshData,
    geometry: &GridGeometry,
    placement: FountainPlacement,
) {
    const SEGMENTS: usize = 24;
    const RADIUS_X_TILES: f32 = 0.74;
    const RADIUS_Z_TILES: f32 = 0.50;
    const BASIN_HEIGHT_PIXELS: f32 = 5.0;

    let (origin_x, _, origin_z, _) = geometry.bounds(placement.column, placement.row);
    // `$80/$90` are the static west-half fountain center; the real animated
    // spray is `$5f`. The oval centers on the block boundary, not at (2, 2).
    let center_x = origin_x + geometry.tile_width * 4.0;
    let center_z = origin_z + geometry.tile_height * 2.15;
    let radius_x = geometry.tile_width * RADIUS_X_TILES;
    let radius_z = geometry.tile_height * RADIUS_Z_TILES;
    let base_height = crate::profile::WATER_HEIGHT * geometry.tile_height / SOURCE_TILE_HEIGHT;
    let top_height = base_height + BASIN_HEIGHT_PIXELS * geometry.tile_height / SOURCE_TILE_HEIGHT;
    let uv_at = |x: f32, z: f32| {
        [
            (x - geometry.origin_x) / (geometry.width as f32 * geometry.tile_width),
            (z - geometry.origin_z) / (geometry.height as f32 * geometry.tile_height),
        ]
    };

    let mut top = Vec::with_capacity(SEGMENTS + 2);
    top.push(([center_x, top_height, center_z], uv_at(center_x, center_z)));
    for segment in 0..=SEGMENTS {
        // Clockwise in X/Z yields an upward-facing triangle fan.
        let angle = -(segment as f32 / SEGMENTS as f32 * std::f32::consts::TAU);
        let x = center_x + angle.cos() * radius_x;
        let z = center_z + angle.sin() * radius_z;
        top.push(([x, top_height, z], uv_at(x, z)));
    }
    append_polygon(&mut mesh.textured, &top, [0.0, 1.0, 0.0], TEXTURED_SHADE);

    for segment in 0..SEGMENTS {
        let angle0 = segment as f32 / SEGMENTS as f32 * std::f32::consts::TAU;
        let angle1 = (segment + 1) as f32 / SEGMENTS as f32 * std::f32::consts::TAU;
        let x0 = center_x + angle0.cos() * radius_x;
        let z0 = center_z + angle0.sin() * radius_z;
        let x1 = center_x + angle1.cos() * radius_x;
        let z1 = center_z + angle1.sin() * radius_z;
        let normal = Vec3::new(
            (angle0.cos() + angle1.cos()) * 0.5,
            0.0,
            (angle0.sin() + angle1.sin()) * 0.5,
        )
        .normalize_or_zero()
        .to_array();
        append_solid_quad(
            &mut mesh.solid,
            [
                [x0, base_height, z0],
                [x0, top_height, z0],
                [x1, top_height, z1],
                [x1, base_height, z1],
            ],
            normal,
            [0.25, 0.35, 0.72, 1.0],
        );
    }
}

fn append_waterfall(
    mesh: &mut SurfaceMeshData,
    geometry: &GridGeometry,
    cells: &[&VisualTile],
    placement: WaterfallPlacement,
    map_origin: [i32; 2],
    levels: Option<[f32; 2]>,
) {
    let [head, landing] =
        levels.unwrap_or([crate::cave::CAVE_ROCK_HEIGHT, crate::profile::GROUND_HEIGHT]);
    let base = landing * geometry.tile_height / SOURCE_TILE_HEIGHT;
    let drop = (head - landing) * geometry.tile_height / SOURCE_TILE_HEIGHT;
    // One continuous sheet, sampled on shared quarter-cell knots. The real
    // head and landing remain exact, while the body pinches inward unevenly
    // and carries shallow relief rather than reading as one flat rectangle.
    let at = |column: f32, row: f32| {
        let across = column - placement.column as f32;
        let along = (row - placement.row as f32) / placement.height as f32;
        let body = if levels.is_some() {
            ((along - 0.10) / 0.80).clamp(0., 1.)
        } else {
            along
        };
        let envelope = (body * std::f32::consts::PI).sin().max(0.);
        let x = column + map_origin[0] as f32;
        let z = row + map_origin[1] as f32;
        let noise = new_bark::meadow_noise(x * 0.61 + 43., z * 1.35 - 17.);
        let left = (1. - across / 0.5).clamp(0., 1.);
        let right = (1. - (placement.width as f32 - across) / 0.5).clamp(0., 1.);
        let inset = if levels.is_some() {
            0.
        } else {
            geometry.tile_width * (0.09 + noise * 0.045) * envelope
        };
        let relief = if levels.is_some() {
            0.
        } else {
            geometry.tile_height
                * 0.045
                * envelope
                * (1. - left.max(right))
                * (x * 2.6 + z * 0.9 + noise * 2.).sin()
        };
        Vec3::new(
            geometry.origin_x + column * geometry.tile_width + inset * (left - right),
            base + drop
                * if levels.is_some() {
                    crate::waterfall::cascade_fraction(along)
                } else {
                    1. - along
                }
                + relief,
            geometry.origin_z + row * geometry.tile_height,
        )
    };
    for source_row in 0..placement.height {
        // Source rows retain their original UV area once on a bounded slope,
        // rather than becoming independent eight-pixel elevation courses.
        for offset_column in 0..placement.width {
            let column = placement.column + offset_column;
            let row = placement.row + source_row;
            let index = row * geometry.width + column;
            let (u0, u1, v0, v1) = geometry.uv(column, row);
            for v in 0..4 {
                for u in 0..4 {
                    let a = u as f32 / 4.;
                    let b = (u + 1) as f32 / 4.;
                    let c = v as f32 / 4.;
                    let d = (v + 1) as f32 / 4.;
                    let points = [
                        at(column as f32 + a, row as f32 + c),
                        at(column as f32 + a, row as f32 + d),
                        at(column as f32 + b, row as f32 + d),
                        at(column as f32 + b, row as f32 + c),
                    ];
                    let normal = (points[1] - points[0])
                        .cross(points[3] - points[0])
                        .normalize();
                    append_quad(
                        mesh,
                        points.map(|p| p.to_array()),
                        normal.to_array(),
                        [
                            [u0 + (u1 - u0) * a, v0 + (v1 - v0) * c],
                            [u0 + (u1 - u0) * a, v0 + (v1 - v0) * d],
                            [u0 + (u1 - u0) * b, v0 + (v1 - v0) * d],
                            [u0 + (u1 - u0) * b, v0 + (v1 - v0) * c],
                        ],
                        TEXTURED_SHADE,
                    );
                }
            }
            debug_assert_eq!(cells[index].source.tile_index, 0x40);
        }
    }
}

fn authored_surface_cell(
    cells: &[&VisualTile],
    shapes: &[CellShape],
    tile_index: u16,
    metatile_id: Option<u16>,
    height: f32,
    tile_height: f32,
) -> Option<usize> {
    let sample = shapes
        .iter()
        .enumerate()
        .filter(|(index, shape)| {
            cells[*index].source.tile_index == tile_index
                && metatile_id.is_none_or(|id| cells[*index].source.metatile_id == id)
                && (shape.surface_height(tile_height) - height).abs() < f32::EPSILON
        })
        .min_by_key(|(index, _)| (cells[*index].row, cells[*index].column))
        .map(|(index, _)| index);
    if sample.is_none() && std::env::var_os("CRYSTAL_VOXEL_TRACE_GROUND").is_some() {
        eprintln!(
            "authored_surface_cell missing sample: {}",
            std::backtrace::Backtrace::force_capture()
        );
    }
    sample
}

fn append_masked_upright_hull(
    textured: &mut SurfaceMeshData,
    solid_mesh: &mut SurfaceMeshData,
    removable_ground: &[bool; 64],
    bounds: [f32; 5],
    uv: [f32; 4],
    solid: SolidKind,
) -> Result<(), TerrainMeshError> {
    let [x0, x1, band_bottom, band_top, plane_z] = bounds;
    let [u0, u1, v0, v1] = uv;

    for pixel_y in 0..SOURCE_TILE_PIXELS {
        let mut pixel_x = 0;
        while pixel_x < SOURCE_TILE_PIXELS {
            while pixel_x < SOURCE_TILE_PIXELS
                && removable_ground[pixel_y * SOURCE_TILE_PIXELS + pixel_x]
            {
                pixel_x += 1;
            }
            let run_start = pixel_x;
            while pixel_x < SOURCE_TILE_PIXELS
                && !removable_ground[pixel_y * SOURCE_TILE_PIXELS + pixel_x]
            {
                pixel_x += 1;
            }
            if run_start == pixel_x {
                continue;
            }

            let x_start = lerp_pixel(x0, x1, run_start);
            let x_end = lerp_pixel(x0, x1, pixel_x);
            let y_top = lerp_pixel(band_top, band_bottom, pixel_y);
            let y_bottom = lerp_pixel(band_top, band_bottom, pixel_y + 1);
            let run_u0 = lerp_pixel(u0, u1, run_start);
            let run_u1 = lerp_pixel(u0, u1, pixel_x);
            let run_v0 = lerp_pixel(v0, v1, pixel_y);
            let run_v1 = lerp_pixel(v0, v1, pixel_y + 1);
            append_quad(
                textured,
                [
                    [x_end, y_bottom, plane_z],
                    [x_end, y_top, plane_z],
                    [x_start, y_top, plane_z],
                    [x_start, y_bottom, plane_z],
                ],
                [0.0, 0.0, 1.0],
                [
                    [run_u1, run_v1],
                    [run_u1, run_v0],
                    [run_u0, run_v0],
                    [run_u0, run_v1],
                ],
                TEXTURED_SHADE,
            );
            if matches!(solid, SolidKind::Tree | SolidKind::CutTree) {
                continue;
            }
            let depth = upright_depth(solid);
            append_quad(
                textured,
                [
                    [x_start, y_bottom, plane_z - depth],
                    [x_start, y_top, plane_z - depth],
                    [x_end, y_top, plane_z - depth],
                    [x_end, y_bottom, plane_z - depth],
                ],
                [0.0, 0.0, -1.0],
                [
                    [run_u0, run_v1],
                    [run_u0, run_v0],
                    [run_u1, run_v0],
                    [run_u1, run_v1],
                ],
                [0.72, 0.72, 0.72, 1.0],
            );
        }
    }

    if matches!(solid, SolidKind::Tree | SolidKind::CutTree) {
        return Ok(());
    }

    let depth = upright_depth(solid);
    let back_z = plane_z - depth;
    for pixel_y in 0..SOURCE_TILE_PIXELS {
        for pixel_x in 0..SOURCE_TILE_PIXELS {
            let index = pixel_y * SOURCE_TILE_PIXELS + pixel_x;
            if removable_ground[index] {
                continue;
            }
            let x_start = lerp_pixel(x0, x1, pixel_x);
            let x_end = lerp_pixel(x0, x1, pixel_x + 1);
            let y_top = lerp_pixel(band_top, band_bottom, pixel_y);
            let y_bottom = lerp_pixel(band_top, band_bottom, pixel_y + 1);
            let open = |x: isize, y: isize| {
                x < 0
                    || y < 0
                    || x >= SOURCE_TILE_PIXELS as isize
                    || y >= SOURCE_TILE_PIXELS as isize
                    || removable_ground[y as usize * SOURCE_TILE_PIXELS + x as usize]
            };
            if open(pixel_x as isize - 1, pixel_y as isize) {
                append_solid_quad(
                    solid_mesh,
                    [
                        [x_start, y_bottom, plane_z],
                        [x_start, y_top, plane_z],
                        [x_start, y_top, back_z],
                        [x_start, y_bottom, back_z],
                    ],
                    [-1.0, 0.0, 0.0],
                    solid_color(solid, Direction::West),
                );
            }
            if open(pixel_x as isize + 1, pixel_y as isize) {
                append_solid_quad(
                    solid_mesh,
                    [
                        [x_end, y_bottom, back_z],
                        [x_end, y_top, back_z],
                        [x_end, y_top, plane_z],
                        [x_end, y_bottom, plane_z],
                    ],
                    [1.0, 0.0, 0.0],
                    solid_color(solid, Direction::East),
                );
            }
            if open(pixel_x as isize, pixel_y as isize - 1) {
                append_solid_quad(
                    solid_mesh,
                    [
                        [x_start, y_top, back_z],
                        [x_end, y_top, back_z],
                        [x_end, y_top, plane_z],
                        [x_start, y_top, plane_z],
                    ],
                    [0.0, 1.0, 0.0],
                    solid_color(solid, Direction::South),
                );
            }
            if open(pixel_x as isize, pixel_y as isize + 1) {
                append_solid_quad(
                    solid_mesh,
                    [
                        [x_start, y_bottom, plane_z],
                        [x_end, y_bottom, plane_z],
                        [x_end, y_bottom, back_z],
                        [x_start, y_bottom, back_z],
                    ],
                    [0.0, -1.0, 0.0],
                    solid_color(solid, Direction::North),
                );
            }
        }
    }
    Ok(())
}

fn upright_depth(solid: SolidKind) -> f32 {
    match solid {
        SolidKind::Tree => 0.0,
        SolidKind::Rock => 8.0,
        SolidKind::Ship => 1.0,
        SolidKind::FlatCard => 0.0,
        SolidKind::Prop => 2.0,
        SolidKind::CutTree => 5.0,
        SolidKind::Flower => 1.0,
        SolidKind::Grass => 2.0,
        SolidKind::Fence => 6.0,
        _ => 1.0,
    }
}

/// Ground decoration stands on the far/north edge of its source cell so an
/// actor whose feet occupy that cell is always closer to the camera. Other
/// cutouts remain centered because their depth participates in real world
/// occlusion (trees, rocks, signs, and cuttable shrubs).
fn upright_plane_z(solid: SolidKind, north_z: f32, south_z: f32) -> f32 {
    if solid == SolidKind::Flower {
        north_z
    } else {
        (north_z + south_z) * 0.5
    }
}

fn decorative_cutout_mask(
    images: &TerrainImageSamples,
    tile: &VisualTile,
    ground_tile: &VisualTile,
    solid: SolidKind,
) -> Result<[bool; 64], TerrainMeshError> {
    let rgba = tile_rgba(images, tile)?;
    let mut removable = [false; 64];
    match solid {
        SolidKind::Grass => {
            let _ = ground_tile;
            // The grass slot is a complete tuft drawing, not the plain-ground
            // tile with a few changed pixels. Keep the darker two Game Boy
            // paint levels as blades and discard the lighter background.
            // This mirrors the reference grass template's tone threshold and
            // avoids erecting an opaque 8x8 lawn card.
            let dark = darker_palette_mask(rgba, 2);
            for index in 0..64 {
                removable[index] = !dark[index];
            }
        }
        SolidKind::Flower => {
            let _ = ground_tile;
            // Flowers keep their dark outline plus every lighter pixel that
            // outline encloses. The source slot animates, so texture alpha
            // still changes while this stable silhouette remains a thin slab.
            let dark = darker_palette_mask(rgba, 2);
            let traversable: Vec<_> = dark.iter().map(|dark| !dark).collect();
            let outside = boundary_connected_mask(8, 8, &traversable);
            for index in 0..64 {
                removable[index] = outside[index];
            }
        }
        _ => unreachable!("only decorative cutouts request a decorative mask"),
    }
    Ok(removable)
}

fn darker_palette_mask(rgba: &[u8], shade_count: usize) -> Vec<bool> {
    let luminance: Vec<_> = rgba
        .chunks_exact(4)
        .map(|pixel| u16::from(pixel[0]) * 3 + u16::from(pixel[1]) * 6 + u16::from(pixel[2]))
        .collect();
    let mut shades = luminance.clone();
    shades.sort_unstable();
    shades.dedup();
    let darkest_half_end = (shades.len() - 1) / 2;
    let threshold = shades[shade_count.saturating_sub(1).min(darkest_half_end)];
    luminance
        .into_iter()
        .map(|value| value <= threshold)
        .collect()
}

fn append_pixel_relief(
    mesh: &mut TerrainMeshData,
    images: &TerrainImageSamples,
    tile: &VisualTile,
    ground_tile: &VisualTile,
    bounds: [f32; 4],
    uv: (f32, f32, f32, f32),
    base_height: f32,
    height: f32,
) -> Result<(), TerrainMeshError> {
    let rgba = tile_rgba(images, tile)?;
    let ground = tile_rgba(images, ground_tile)?;
    let equals_ground: Vec<_> = rgba
        .chunks_exact(4)
        .zip(ground.chunks_exact(4))
        .map(|(source, base)| source == base)
        .collect();
    let outside = boundary_connected_mask(8, 8, &equals_ground);
    let on = |x: isize, y: isize| {
        x >= 0 && y >= 0 && x < 8 && y < 8 && !outside[y as usize * 8 + x as usize]
    };
    let [x0, x1, z0, z1] = bounds;
    let (u0, u1, v0, v1) = uv;
    for py in 0_usize..8 {
        for px in 0_usize..8 {
            if !on(px as isize, py as isize) {
                continue;
            }
            let px0 = lerp_pixel(x0, x1, px as usize);
            let px1 = lerp_pixel(x0, x1, px as usize + 1);
            let pz0 = lerp_pixel(z0, z1, py as usize);
            let pz1 = lerp_pixel(z0, z1, py as usize + 1);
            let pu0 = lerp_pixel(u0, u1, px as usize);
            let pu1 = lerp_pixel(u0, u1, px as usize + 1);
            let pv0 = lerp_pixel(v0, v1, py as usize);
            let pv1 = lerp_pixel(v0, v1, py as usize + 1);
            append_quad(
                &mut mesh.textured,
                [
                    [px0, base_height + height, pz0],
                    [px0, base_height + height, pz1],
                    [px1, base_height + height, pz1],
                    [px1, base_height + height, pz0],
                ],
                [0.0, 1.0, 0.0],
                [[pu0, pv0], [pu0, pv1], [pu1, pv1], [pu1, pv0]],
                TEXTURED_SHADE,
            );
            for (nx, ny, direction) in [
                (px as isize - 1, py as isize, Direction::West),
                (px as isize + 1, py as isize, Direction::East),
                (px as isize, py as isize - 1, Direction::North),
                (px as isize, py as isize + 1, Direction::South),
            ] {
                if on(nx, ny) {
                    continue;
                }
                let positions = match direction {
                    Direction::West => [
                        [px0, base_height, pz0],
                        [px0, base_height + height, pz0],
                        [px0, base_height + height, pz1],
                        [px0, base_height, pz1],
                    ],
                    Direction::East => [
                        [px1, base_height, pz1],
                        [px1, base_height + height, pz1],
                        [px1, base_height + height, pz0],
                        [px1, base_height, pz0],
                    ],
                    Direction::North => [
                        [px1, base_height, pz0],
                        [px1, base_height + height, pz0],
                        [px0, base_height + height, pz0],
                        [px0, base_height, pz0],
                    ],
                    Direction::South => [
                        [px0, base_height, pz1],
                        [px0, base_height + height, pz1],
                        [px1, base_height + height, pz1],
                        [px1, base_height, pz1],
                    ],
                };
                append_solid_quad(
                    &mut mesh.solid,
                    positions,
                    match direction {
                        Direction::West => [-1.0, 0.0, 0.0],
                        Direction::East => [1.0, 0.0, 0.0],
                        Direction::North => [0.0, 0.0, -1.0],
                        Direction::South => [0.0, 0.0, 1.0],
                    },
                    solid_color(SolidKind::Prop, direction),
                );
            }
        }
    }
    Ok(())
}

#[allow(clippy::too_many_arguments)]
fn grouped_boundary_ground_mask(
    images: &TerrainImageSamples,
    cells: &[&VisualTile],
    shapes: &[CellShape],
    geometry: &GridGeometry,
    column: usize,
    row: usize,
    index: usize,
    ground_tile: &VisualTile,
) -> Result<[bool; 64], TerrainMeshError> {
    let CellShape::FacadeBand {
        plane_subtile_row,
        band_from_top,
        band_count,
        ground_tile_index,
        solid,
    } = shapes[index]
    else {
        return Ok([false; 64]);
    };
    let target_plane =
        row as isize - cells[index].source.subtile_row as isize + plane_subtile_row as isize;
    let mut bands_by_column = vec![vec![None; usize::from(band_count)]; geometry.width];
    for (candidate_index, shape) in shapes.iter().copied().enumerate() {
        let CellShape::FacadeBand {
            plane_subtile_row: candidate_plane_row,
            band_from_top: candidate_band,
            band_count: candidate_count,
            ground_tile_index: candidate_ground,
            solid: candidate_solid,
        } = shape
        else {
            continue;
        };
        if candidate_count != band_count
            || candidate_ground != ground_tile_index
            || candidate_solid != solid
        {
            continue;
        }
        let candidate_row = candidate_index / geometry.width;
        let candidate_column = candidate_index % geometry.width;
        let candidate_plane = candidate_row as isize
            - cells[candidate_index].source.subtile_row as isize
            + candidate_plane_row as isize;
        if candidate_plane == target_plane && candidate_band < band_count {
            bands_by_column[candidate_column][usize::from(candidate_band)] = Some(candidate_index);
        }
    }
    let complete = |candidate_column: usize| {
        bands_by_column[candidate_column]
            .iter()
            .all(Option::is_some)
    };
    // A group clipped by the viewport has no trustworthy outer silhouette.
    // Keep the visible fragment opaque instead of treating its clipped edge
    // as transparent background (or disabling the optional renderer).
    if !complete(column) {
        return Ok([false; 64]);
    }
    let mut first_column = column;
    while first_column > 0 && complete(first_column - 1) {
        first_column -= 1;
    }
    let mut last_column = column;
    while last_column + 1 < geometry.width && complete(last_column + 1) {
        last_column += 1;
    }

    let group_columns = last_column - first_column + 1;
    let pixel_width = group_columns * SOURCE_TILE_PIXELS;
    let pixel_height = usize::from(band_count) * SOURCE_TILE_PIXELS;
    let ground = tile_rgba(images, ground_tile)?;
    let mut equals_ground = vec![false; pixel_width * pixel_height];
    let mut group_rgba = vec![0_u8; pixel_width * pixel_height * 4];
    for group_column in first_column..=last_column {
        for band in 0..usize::from(band_count) {
            let source_index = bands_by_column[group_column][band]
                .expect("complete facade group column was checked");
            let source = tile_rgba(images, cells[source_index])?;
            for pixel_y in 0..SOURCE_TILE_PIXELS {
                for pixel_x in 0..SOURCE_TILE_PIXELS {
                    let group_x = (group_column - first_column) * SOURCE_TILE_PIXELS + pixel_x;
                    let group_y = band * SOURCE_TILE_PIXELS + pixel_y;
                    equals_ground[group_y * pixel_width + group_x] =
                        pixels_equal(source, ground, pixel_x, pixel_y);
                    let source_offset = (pixel_y * SOURCE_TILE_PIXELS + pixel_x) * 4;
                    let group_offset = (group_y * pixel_width + group_x) * 4;
                    group_rgba[group_offset..group_offset + 4]
                        .copy_from_slice(&source[source_offset..source_offset + 4]);
                }
            }
        }
    }
    let removable_group = if solid == SolidKind::Fence {
        // Fence art deliberately uses its middle tones as structure.
        // Preserve the three darker Game Boy levels and flood only the
        // brightest boundary-connected paint, matching the reference
        // renderer's opaque post path instead of reducing rails to their
        // darkest outline.
        let dark = darker_palette_mask(&group_rgba, 3);
        let traversable: Vec<_> = dark.iter().map(|dark| !dark).collect();
        boundary_connected_mask(pixel_width, pixel_height, &traversable)
    } else if solid == SolidKind::Prop && cells[index].source.tileset_id.as_ref() == "kanto" {
        // Kanto signs and vertical fence posts are black-outline drawings.
        // Their surrounding paint is not always byte-identical to one ground
        // tile after palette assignment. Preserve the darker outline plus
        // enclosed face pixels, and flood the remaining background away.
        let dark = darker_palette_mask(&group_rgba, 2);
        let traversable: Vec<_> = dark.iter().map(|dark| !dark).collect();
        boundary_connected_mask(pixel_width, pixel_height, &traversable)
    } else {
        boundary_connected_mask(pixel_width, pixel_height, &equals_ground)
    };
    let mut removable_cell = [false; 64];
    let cell_x = (column - first_column) * SOURCE_TILE_PIXELS;
    let cell_y = usize::from(band_from_top) * SOURCE_TILE_PIXELS;
    for pixel_y in 0..SOURCE_TILE_PIXELS {
        for pixel_x in 0..SOURCE_TILE_PIXELS {
            removable_cell[pixel_y * SOURCE_TILE_PIXELS + pixel_x] =
                removable_group[(cell_y + pixel_y) * pixel_width + cell_x + pixel_x];
        }
    }
    Ok(removable_cell)
}

fn boundary_connected_mask(width: usize, height: usize, equals_ground: &[bool]) -> Vec<bool> {
    debug_assert_eq!(equals_ground.len(), width * height);
    let mut removable = vec![false; equals_ground.len()];
    let mut pending = VecDeque::new();
    for y in 0..height {
        for x in 0..width {
            if x != 0 && y != 0 && x + 1 != width && y + 1 != height {
                continue;
            }
            let index = y * width + x;
            if equals_ground[index] {
                if !removable[index] {
                    removable[index] = true;
                    pending.push_back((x, y));
                }
            }
        }
    }
    while let Some((x, y)) = pending.pop_front() {
        for (next_x, next_y) in [
            x.checked_sub(1).map(|next| (next, y)),
            (x + 1 < width).then_some((x + 1, y)),
            y.checked_sub(1).map(|next| (x, next)),
            (y + 1 < height).then_some((x, y + 1)),
        ]
        .into_iter()
        .flatten()
        {
            let index = next_y * width + next_x;
            if !removable[index] && equals_ground[index] {
                removable[index] = true;
                pending.push_back((next_x, next_y));
            }
        }
    }
    removable
}

fn tile_rgba<'a>(
    images: &'a TerrainImageSamples,
    tile: &VisualTile,
) -> Result<&'a [u8], TerrainMeshError> {
    let sample =
        images
            .pixels
            .get(&tile.texture.id())
            .ok_or(TerrainMeshError::MissingMaskImage {
                column: tile.column,
                row: tile.row,
            })?;
    match sample {
        TileImageSample::Rgba(pixels) => Ok(pixels),
        TileImageSample::Invalid => Err(TerrainMeshError::InvalidMaskImage {
            column: tile.column,
            row: tile.row,
        }),
    }
}

fn pixels_equal(source: &[u8], ground: &[u8], x: usize, y: usize) -> bool {
    let offset = (y * SOURCE_TILE_PIXELS + x) * 4;
    source[offset..offset + 4] == ground[offset..offset + 4]
}

fn lerp_pixel(start: f32, end: f32, pixel: usize) -> f32 {
    start + (end - start) * pixel as f32 / SOURCE_TILE_PIXELS as f32
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum Direction {
    North,
    South,
    West,
    East,
}

impl Direction {
    const ALL: [Self; 4] = [Self::North, Self::South, Self::West, Self::East];

    fn offset(self) -> (isize, isize) {
        match self {
            Self::North => (0, -1),
            Self::South => (0, 1),
            Self::West => (-1, 0),
            Self::East => (1, 0),
        }
    }

    fn lateral_offsets(self) -> ((isize, isize), (isize, isize)) {
        match self {
            Self::East => ((0, 1), (0, -1)),
            Self::West => ((0, -1), (0, 1)),
            Self::South => ((-1, 0), (1, 0)),
            Self::North => ((1, 0), (-1, 0)),
        }
    }
}

fn append_ramp_sidewalls(
    mesh: &mut TerrainMeshData,
    geometry: &GridGeometry,
    shapes: &[CellShape],
    column: usize,
    row: usize,
    north_height: f32,
    south_height: f32,
) {
    let (x0, x1, z0, z1) = geometry.bounds(column, row);
    for (direction, neighbor_column) in [
        (Direction::West, column.checked_sub(1)),
        (
            Direction::East,
            (column + 1 < geometry.width).then_some(column + 1),
        ),
    ] {
        let Some(neighbor_column) = neighbor_column else {
            continue;
        };
        let neighbor =
            shapes[row * geometry.width + neighbor_column].surface_height(geometry.tile_height);
        if neighbor <= north_height.min(south_height) {
            continue;
        }
        let color = solid_color(SolidKind::Bank, direction);
        match direction {
            Direction::West => append_solid_quad(
                &mut mesh.solid,
                [
                    [x0, south_height, z1],
                    [x0, north_height, z0],
                    [x0, neighbor, z0],
                    [x0, neighbor, z1],
                ],
                [-1.0, 0.0, 0.0],
                color,
            ),
            Direction::East => append_solid_quad(
                &mut mesh.solid,
                [
                    [x1, south_height, z1],
                    [x1, neighbor, z1],
                    [x1, neighbor, z0],
                    [x1, north_height, z0],
                ],
                [1.0, 0.0, 0.0],
                color,
            ),
            Direction::North | Direction::South => unreachable!(),
        }
    }
}

/// Ease the grassy end of a south-facing ledge into adjacent flat ground.
/// The terminal cap and its front lip share one slope; tapering only the cap
/// leaves a raised wedge at the corner. Neighboring columns retain their tier.
fn taper_johto_ledge_ends(cells: &[&VisualTile], shapes: &mut [CellShape], width: usize) {
    for index in 0..shapes.len() {
        let source = &cells[index].source;
        if source.tileset_id.as_ref() != "johto"
            || source.metatile_id != 0x57
            || source.subtile_row >= 4
        {
            continue;
        }
        let height = match shapes[index] {
            CellShape::RaisedTop {
                height,
                solid: SolidKind::Bank,
            }
            | CellShape::LedgeBand {
                height,
                face: LedgeFace::South,
                ..
            } => height,
            _ => continue,
        };
        let column = index % width;
        if source.subtile_column == 3
            && column + 1 < width
            && matches!(shapes[index + 1], CellShape::Flat)
        {
            shapes[index] = CellShape::RampEast {
                west_height: height,
                east_height: 0.0,
            };
        } else if source.subtile_column == 0
            && column > 0
            && matches!(shapes[index - 1], CellShape::Flat)
        {
            shapes[index] = CellShape::RampEast {
                west_height: 0.0,
                east_height: height,
            };
        }
    }
}

fn append_east_ramp_sidewalls(
    mesh: &mut TerrainMeshData,
    geometry: &GridGeometry,
    shapes: &[CellShape],
    column: usize,
    row: usize,
    west_height: f32,
    east_height: f32,
) {
    let (x0, x1, z0, z1) = geometry.bounds(column, row);
    let is_east_ramp = |column: usize, row: usize| {
        matches!(
            shapes[row * geometry.width + column],
            CellShape::RampEast { .. }
        )
    };
    if row + 1 >= geometry.height || !is_east_ramp(column, row + 1) {
        append_solid_quad(
            &mut mesh.solid,
            [
                [x0, 0.0, z1],
                [x1, 0.0, z1],
                [x1, east_height, z1],
                [x0, west_height, z1],
            ],
            [0.0, 0.0, 1.0],
            solid_color(SolidKind::Bank, Direction::South),
        );
    }
    if row == 0 || !is_east_ramp(column, row - 1) {
        append_solid_quad(
            &mut mesh.solid,
            [
                [x0, 0.0, z0],
                [x0, west_height, z0],
                [x1, east_height, z0],
                [x1, 0.0, z0],
            ],
            [0.0, 0.0, -1.0],
            solid_color(SolidKind::Bank, Direction::North),
        );
    }
    if column + 1 >= geometry.width || !is_east_ramp(column + 1, row) {
        append_solid_quad(
            &mut mesh.solid,
            [
                [x1, 0.0, z1],
                [x1, 0.0, z0],
                [x1, east_height, z0],
                [x1, east_height, z1],
            ],
            [1.0, 0.0, 0.0],
            solid_color(SolidKind::Bank, Direction::East),
        );
    }
}

fn append_exposed_sides(
    mesh: &mut TerrainMeshData,
    map: &str,
    geometry: &GridGeometry,
    cells: &[&VisualTile],
    shapes: &[CellShape],
    bank_runs: &[Option<BankColumnRun>],
    column: usize,
    row: usize,
) {
    let index = row * geometry.width + column;
    if let CellShape::RampNorth {
        north_height,
        south_height,
    } = shapes[index]
    {
        append_ramp_sidewalls(
            mesh,
            geometry,
            shapes,
            column,
            row,
            north_height * geometry.tile_height / SOURCE_TILE_HEIGHT,
            south_height * geometry.tile_height / SOURCE_TILE_HEIGHT,
        );
        return;
    }
    if let CellShape::RampEast {
        west_height,
        east_height,
    } = shapes[index]
    {
        let scale = geometry.tile_height / SOURCE_TILE_HEIGHT;
        append_east_ramp_sidewalls(
            mesh,
            geometry,
            shapes,
            column,
            row,
            west_height * scale,
            east_height * scale,
        );
        return;
    }
    let top = shapes[index].surface_height(geometry.tile_height);
    let (x0, x1, z0, z1) = geometry.bounds(column, row);
    let mineral = outdoor_mountains::enabled(map)
        && outdoor_mountains::permanent(&cells[index].source, shapes[index]);

    for direction in Direction::ALL {
        let (dx, dz) = direction.offset();
        let neighbor_column = column as isize + dx;
        let neighbor_row = row as isize + dz;
        // A viewport boundary is unknown continuation, not a diorama cliff.
        if neighbor_column < 0
            || neighbor_row < 0
            || neighbor_column >= geometry.width as isize
            || neighbor_row >= geometry.height as isize
        {
            continue;
        }
        let neighbor_column = neighbor_column as usize;
        let neighbor_row = neighbor_row as usize;
        let neighbor_index = neighbor_row * geometry.width + neighbor_column;
        let object_floor = if mineral {
            outdoor_mountains::object_floor_height(
                &cells[neighbor_index].source,
                shapes[neighbor_index],
                mesh.footing_heights.get(neighbor_index).copied(),
                geometry.tile_height,
            )
        } else {
            None
        };
        let bottom = object_floor
            .unwrap_or_else(|| shapes[neighbor_index].surface_height(geometry.tile_height));
        if bottom >= top {
            continue;
        }
        if matches!(direction, Direction::South)
            && facade_covers_south_edge(
                cells[neighbor_index],
                shapes[neighbor_index],
                neighbor_row,
                top,
                geometry.tile_height,
            )
        {
            continue;
        }
        if top == 0.0 && matches!(shapes[neighbor_index], CellShape::Water) {
            append_textured_shoreline(
                &mut mesh.textured,
                geometry,
                column,
                row,
                direction,
                [x0, x1, z0, z1],
                bottom,
                top,
            );
            continue;
        }

        if shapes[index].solid_kind() == SolidKind::Ship {
            append_textured_ship_side(
                &mut mesh.textured,
                geometry,
                column,
                row,
                direction,
                [x0, x1, z0, z1],
                bottom,
                top,
            );
            continue;
        }

        // Game Corner $0b is the authored dark south end of a 16px machine
        // bank. Its final two native tile rows are the two cabinet courses;
        // map each once instead of covering the bank with a blank prop cap.
        if direction == Direction::South
            && cells[index].source.tileset_id.as_ref() == "game_corner"
            && cells[index].source.metatile_id == 0x0b
            && cells[index].source.subtile_row == 3
            && row > 0
        {
            let middle = bottom + (top - bottom) * 0.5;
            for (source_index, y0, y1) in [
                (index - geometry.width, middle, top),
                (index, bottom, middle),
            ] {
                let (u0, u1, v0, v1) =
                    geometry.uv(source_index % geometry.width, source_index / geometry.width);
                append_quad(
                    &mut mesh.textured,
                    [[x1, y0, z1], [x1, y1, z1], [x0, y1, z1], [x0, y0, z1]],
                    [0.0, 0.0, 1.0],
                    [[u1, v1], [u1, v0], [u0, v0], [u0, v1]],
                    TEXTURED_SHADE,
                );
            }
            continue;
        }

        if let Some(run) = bank_runs[index] {
            let height_at = |offset: (isize, isize)| {
                let lateral_column = column as isize + offset.0;
                let lateral_row = row as isize + offset.1;
                if lateral_column < 0
                    || lateral_row < 0
                    || lateral_column >= geometry.width as isize
                    || lateral_row >= geometry.height as isize
                {
                    // Outside the published grid is unknown continuation,
                    // never evidence for an exposed mound corner.
                    top
                } else {
                    shapes[lateral_row as usize * geometry.width + lateral_column as usize]
                        .surface_height(geometry.tile_height)
                }
            };
            let (left, right) = direction.lateral_offsets();
            append_bank_run_side(
                &mut mesh.textured,
                geometry,
                cells,
                shapes,
                run,
                column,
                direction,
                [x0, x1, z0, z1],
                bottom,
                top,
                [height_at(left), height_at(right)],
            );
            continue;
        }

        let solid = if matches!(shapes[index], CellShape::Water)
            || matches!(shapes[neighbor_index], CellShape::Water)
        {
            SolidKind::Bank
        } else {
            shapes[index].solid_kind()
        };
        let color = solid_color(solid, direction);
        // A cave rock's return face often has no authored upright band.
        // Keep its source identity so the cave finishing pass can join this
        // face to the front scarp, rather than leave an ochre fallback strip.
        let cave_return = matches!(
            cells[index].source.tileset_id.as_ref(),
            "cave" | "dark_cave"
        );
        let first = mesh.solid.positions.len();
        match direction {
            Direction::North => append_solid_quad(
                &mut mesh.solid,
                [
                    [x0, bottom, z0],
                    [x0, top, z0],
                    [x1, top, z0],
                    [x1, bottom, z0],
                ],
                [0.0, 0.0, -1.0],
                color,
            ),
            Direction::South => append_solid_quad(
                &mut mesh.solid,
                [
                    [x1, bottom, z1],
                    [x1, top, z1],
                    [x0, top, z1],
                    [x0, bottom, z1],
                ],
                [0.0, 0.0, 1.0],
                color,
            ),
            Direction::West => append_solid_quad(
                &mut mesh.solid,
                [
                    [x0, bottom, z1],
                    [x0, top, z1],
                    [x0, top, z0],
                    [x0, bottom, z0],
                ],
                [-1.0, 0.0, 0.0],
                color,
            ),
            Direction::East => append_solid_quad(
                &mut mesh.solid,
                [
                    [x1, bottom, z0],
                    [x1, top, z0],
                    [x1, top, z1],
                    [x1, bottom, z1],
                ],
                [1.0, 0.0, 0.0],
                color,
            ),
        }
        if cave_return {
            let positions: [[f32; 3]; 4] = mesh.solid.positions[first..].try_into().unwrap();
            let normal = mesh.solid.normals[first];
            if new_bark::cave_finish::shallow_face(
                &positions,
                normal,
                &cells[index].source,
                geometry,
            )
            .is_some()
                || new_bark::cave_finish::enclosing_color(
                    &positions,
                    normal,
                    &cells[index].source,
                    geometry,
                )
                .is_some()
            {
                mesh.solid.positions.truncate(first);
                mesh.solid.normals.truncate(first);
                mesh.solid.colors.truncate(first);
                mesh.solid.uvs.truncate(first);
                mesh.solid.indices.truncate(mesh.solid.indices.len() - 6);
                let (u0, u1, v0, v1) = geometry.uv(column, row);
                append_quad(
                    &mut mesh.textured,
                    positions,
                    normal,
                    [[u0, v1], [u0, v0], [u1, v0], [u1, v1]],
                    color,
                );
            }
        }
    }
}

#[allow(clippy::too_many_arguments)]
fn append_textured_ship_side(
    mesh: &mut SurfaceMeshData,
    geometry: &GridGeometry,
    column: usize,
    row: usize,
    direction: Direction,
    bounds: [f32; 4],
    bottom: f32,
    top: f32,
) {
    let [x0, x1, z0, z1] = bounds;
    let (u0, u1, v0, v1) = geometry.uv(column, row);
    let first_band = (bottom / geometry.tile_height).floor() as i32;
    let last_band = (top / geometry.tile_height).ceil() as i32;
    for band in first_band..last_band {
        let band_floor = band as f32 * geometry.tile_height;
        let band_ceiling = band_floor + geometry.tile_height;
        let band_bottom = bottom.max(band_floor);
        let band_top = top.min(band_ceiling);
        if band_top <= band_bottom {
            continue;
        }
        let crop_top = (band_ceiling - band_top) / geometry.tile_height;
        let crop_bottom = (band_ceiling - band_bottom) / geometry.tile_height;
        let cv0 = v0 + (v1 - v0) * crop_top;
        let cv1 = v0 + (v1 - v0) * crop_bottom;
        let shade = match direction {
            Direction::North => 0.68,
            Direction::South => 1.0,
            Direction::West => 0.76,
            Direction::East => 0.86,
        };
        let color = [shade, shade, shade, 1.0];
        let (positions, normal, uvs) = match direction {
            Direction::North => (
                [
                    [x0, band_bottom, z0],
                    [x0, band_top, z0],
                    [x1, band_top, z0],
                    [x1, band_bottom, z0],
                ],
                [0.0, 0.0, -1.0],
                [[u0, cv1], [u0, cv0], [u1, cv0], [u1, cv1]],
            ),
            Direction::South => (
                [
                    [x1, band_bottom, z1],
                    [x1, band_top, z1],
                    [x0, band_top, z1],
                    [x0, band_bottom, z1],
                ],
                [0.0, 0.0, 1.0],
                [[u1, cv1], [u1, cv0], [u0, cv0], [u0, cv1]],
            ),
            Direction::West => (
                [
                    [x0, band_bottom, z1],
                    [x0, band_top, z1],
                    [x0, band_top, z0],
                    [x0, band_bottom, z0],
                ],
                [-1.0, 0.0, 0.0],
                [[u1, cv1], [u1, cv0], [u0, cv0], [u0, cv1]],
            ),
            Direction::East => (
                [
                    [x1, band_bottom, z0],
                    [x1, band_top, z0],
                    [x1, band_top, z1],
                    [x1, band_bottom, z1],
                ],
                [1.0, 0.0, 0.0],
                [[u0, cv1], [u0, cv0], [u1, cv0], [u1, cv1]],
            ),
        };
        append_quad(mesh, positions, normal, uvs, color);
    }
}

#[allow(clippy::too_many_arguments)]
fn append_bank_run_side(
    textured_mesh: &mut SurfaceMeshData,
    geometry: &GridGeometry,
    cells: &[&VisualTile],
    shapes: &[CellShape],
    run: BankColumnRun,
    column: usize,
    direction: Direction,
    bounds: [f32; 4],
    bottom: f32,
    top: f32,
    lateral_heights: [f32; 2],
) {
    let [x0, x1, z0, z1] = bounds;
    let shade = match direction {
        Direction::South => 0.90,
        Direction::West => 0.72,
        Direction::East => 0.84,
        Direction::North => 0.68,
    };
    // Water is recessed below zero. Clamping the first course to zero left
    // an open slit beneath every bank meeting that water. Keep the signed
    // foundation course while retaining the original above-ground art order.
    let first_band = (bottom / geometry.tile_height).floor() as i32;
    let last_band = (top / geometry.tile_height).ceil().max(0.0) as i32;
    for band in first_band..last_band {
        let local_band = if band < 0 {
            0
        } else {
            (band - first_band.max(0)) as usize
        };
        let band_floor = band as f32 * geometry.tile_height;
        let band_ceiling = band_floor + geometry.tile_height;
        let band_bottom = bottom.max(band_floor);
        let band_top = top.min(band_ceiling);
        let fallback_row = match direction {
            Direction::North => (run.north + local_band).min(run.front),
            Direction::South | Direction::West | Direction::East => {
                run.front.saturating_sub(local_band).max(run.north)
            }
        };
        let authored_source =
            authored_bank_face_cell(cells, shapes, geometry, run, column, direction, local_band);
        let source = authored_source.unwrap_or(fallback_row * geometry.width + column);
        let (u0, u1, v0, v1) = geometry.uv(source % geometry.width, source / geometry.width);
        let crop_top = (band_ceiling - band_top) / geometry.tile_height;
        let crop_bottom = (band_ceiling - band_bottom) / geometry.tile_height;
        let cropped_v0 = v0 + (v1 - v0) * crop_top;
        let cropped_v1 = v0 + (v1 - v0) * crop_bottom;
        let ao = side_ao_shades(
            lateral_heights[0],
            lateral_heights[1],
            band_bottom,
            band_top,
            band_bottom <= bottom + f32::EPSILON,
            shade,
        );
        let colors = [
            [ao[1], ao[1], ao[1], 1.0],
            [ao[2], ao[2], ao[2], 1.0],
            [ao[3], ao[3], ao[3], 1.0],
            [ao[0], ao[0], ao[0], 1.0],
        ];
        let (positions, normal, uvs) = match direction {
            Direction::South => (
                [
                    [x1, band_bottom, z1],
                    [x1, band_top, z1],
                    [x0, band_top, z1],
                    [x0, band_bottom, z1],
                ],
                [0.0, 0.0, 1.0],
                [
                    [u1, cropped_v1],
                    [u1, cropped_v0],
                    [u0, cropped_v0],
                    [u0, cropped_v1],
                ],
            ),
            Direction::North => (
                [
                    [x0, band_bottom, z0],
                    [x0, band_top, z0],
                    [x1, band_top, z0],
                    [x1, band_bottom, z0],
                ],
                [0.0, 0.0, -1.0],
                [
                    [u0, cropped_v1],
                    [u0, cropped_v0],
                    [u1, cropped_v0],
                    [u1, cropped_v1],
                ],
            ),
            Direction::West => (
                [
                    [x0, band_bottom, z1],
                    [x0, band_top, z1],
                    [x0, band_top, z0],
                    [x0, band_bottom, z0],
                ],
                [-1.0, 0.0, 0.0],
                [
                    [u1, cropped_v1],
                    [u1, cropped_v0],
                    [u0, cropped_v0],
                    [u0, cropped_v1],
                ],
            ),
            Direction::East => (
                [
                    [x1, band_bottom, z0],
                    [x1, band_top, z0],
                    [x1, band_top, z1],
                    [x1, band_bottom, z1],
                ],
                [1.0, 0.0, 0.0],
                [
                    [u0, cropped_v1],
                    [u0, cropped_v0],
                    [u1, cropped_v0],
                    [u1, cropped_v1],
                ],
            ),
        };
        append_quad_colors(textured_mesh, positions, normal, uvs, colors);
    }
}

/// Selects only the authored upright courses for a bank face. A mountain
/// run also contains horizontal plateau cells; walking backward through the
/// complete run paints those ground tiles onto tall cliff walls. The source
/// drawing is instead folded bottom-to-top and repeated for additional
/// elevation tiers, matching the reference renderer's authored-upright rule.
fn authored_bank_face_cell(
    cells: &[&VisualTile],
    shapes: &[CellShape],
    geometry: &GridGeometry,
    run: BankColumnRun,
    column: usize,
    direction: Direction,
    local_band: usize,
) -> Option<usize> {
    let authored_face = match direction {
        Direction::South | Direction::North => LedgeFace::South,
        Direction::West => LedgeFace::West,
        Direction::East => LedgeFace::East,
    };
    let mut courses = Vec::new();
    for row in run.north..=run.front {
        let index = row * geometry.width + column;
        let CellShape::LedgeBand {
            face,
            band_from_top,
            band_count,
            ..
        } = shapes[index]
        else {
            continue;
        };
        if face == authored_face {
            courses.push((band_from_top, band_count, index));
        }
    }
    let band_count = courses.iter().map(|(_, count, _)| *count).max()?;
    let wanted_from_top = band_count - 1 - (local_band as u8 % band_count);
    let repeats_above_authored_course = local_band >= band_count as usize;
    let is_doorway =
        |index: usize| matches!(cells[index].source.tile_index, 0x46 | 0x47 | 0x56 | 0x57);
    // The exposed front owns the visible course. An earlier ledge within
    // this connected run must not replace its doorway with plain rock.
    if let Some(index) = courses.iter().rev().find_map(|(band, _, index)| {
        (*band == wanted_from_top && (!repeats_above_authored_course || !is_doorway(*index)))
            .then_some(*index)
    }) {
        return Some(index);
    }
    // A doorway may occupy the only matching course in this column. For an
    // additional elevation tier, borrow the same authored rock band from a
    // neighboring column rather than stamping a second entrance.
    if repeats_above_authored_course {
        for row in run.north..=run.front {
            for source_column in 0..geometry.width {
                let index = row * geometry.width + source_column;
                let CellShape::LedgeBand {
                    face,
                    band_from_top,
                    ..
                } = shapes[index]
                else {
                    continue;
                };
                if face == authored_face && band_from_top == wanted_from_top && !is_doorway(index) {
                    return Some(index);
                }
            }
        }
    }
    None
}

fn side_ao_shades(
    left_height: f32,
    right_height: f32,
    bottom: f32,
    top: f32,
    crease: bool,
    shade: f32,
) -> [f32; 4] {
    const AO_EDGE: f32 = 0.664;
    const AO_FLOOR: f32 = 0.25;
    let corner = (AO_EDGE * AO_EDGE).max(AO_FLOOR);
    let base = if crease { AO_EDGE } else { 1.0 };
    [
        shade
            * if left_height > bottom {
                if crease { corner } else { AO_EDGE }
            } else {
                base
            },
        shade
            * if right_height > bottom {
                if crease { corner } else { AO_EDGE }
            } else {
                base
            },
        shade * if right_height > top { AO_EDGE } else { 1.0 },
        shade * if left_height > top { AO_EDGE } else { 1.0 },
    ]
}

#[allow(clippy::too_many_arguments)]
fn append_textured_shoreline(
    mesh: &mut SurfaceMeshData,
    geometry: &GridGeometry,
    column: usize,
    row: usize,
    direction: Direction,
    bounds: [f32; 4],
    bottom: f32,
    top: f32,
) {
    let [x0, x1, z0, z1] = bounds;
    let (u0, u1, v0, v1) = geometry.uv(column, row);
    let source_fraction = ((top - bottom) / geometry.tile_height).clamp(0.0, 1.0);
    let cropped_v0 = v1 - (v1 - v0) * source_fraction;
    let shade = match direction {
        Direction::North => 0.68,
        Direction::South => 1.0,
        Direction::West => 0.76,
        Direction::East => 0.86,
    };
    let color = [shade, shade, shade, 1.0];
    let (positions, normal, uvs) = match direction {
        Direction::North => (
            [
                [x0, bottom, z0],
                [x0, top, z0],
                [x1, top, z0],
                [x1, bottom, z0],
            ],
            [0.0, 0.0, -1.0],
            [[u0, v1], [u0, cropped_v0], [u1, cropped_v0], [u1, v1]],
        ),
        Direction::South => (
            [
                [x1, bottom, z1],
                [x1, top, z1],
                [x0, top, z1],
                [x0, bottom, z1],
            ],
            [0.0, 0.0, 1.0],
            [[u1, v1], [u1, cropped_v0], [u0, cropped_v0], [u0, v1]],
        ),
        Direction::West => (
            [
                [x0, bottom, z1],
                [x0, top, z1],
                [x0, top, z0],
                [x0, bottom, z0],
            ],
            [-1.0, 0.0, 0.0],
            [[u1, v1], [u1, cropped_v0], [u0, cropped_v0], [u0, v1]],
        ),
        Direction::East => (
            [
                [x1, bottom, z0],
                [x1, top, z0],
                [x1, top, z1],
                [x1, bottom, z1],
            ],
            [1.0, 0.0, 0.0],
            [[u0, v1], [u0, cropped_v0], [u1, cropped_v0], [u1, v1]],
        ),
    };
    append_quad(mesh, positions, normal, uvs, color);
}

fn facade_covers_south_edge(
    tile: &VisualTile,
    shape: CellShape,
    row: usize,
    raised_height: f32,
    tile_height: f32,
) -> bool {
    let (plane_subtile_row, band_from_top, band_count) = match shape {
        CellShape::FacadeBand {
            plane_subtile_row,
            band_from_top,
            band_count,
            ..
        }
        | CellShape::LedgeBand {
            face: LedgeFace::South,
            plane_subtile: plane_subtile_row,
            band_from_top,
            band_count,
            ..
        } => (plane_subtile_row, band_from_top, band_count),
        _ => return false,
    };
    if band_from_top != 0 || band_count as f32 * tile_height < raised_height {
        return false;
    }
    row as isize - tile.source.subtile_row as isize + plane_subtile_row as isize == row as isize
}

fn append_top(mesh: &mut SurfaceMeshData, bounds: [f32; 4], height: f32, uv: (f32, f32, f32, f32)) {
    append_top_shaded(mesh, bounds, height, uv, TEXTURED_SHADE);
}

/// Keep proven pool samples inside their own atlas cell. Exact boundary UVs
/// can round into the preceding rock row, selecting its zero water-mask role
/// and exposing a thin strip of native outline beneath a modeled bank.
fn cave_pool_uv(tile: &VisualTile, uv: (f32, f32, f32, f32)) -> (f32, f32, f32, f32) {
    if !matches!(tile.source.tileset_id.as_ref(), "cave" | "dark_cave")
        || tile.source.tile_index != 0x14
        || !tile
            .animation_frames
            .as_ref()
            .is_some_and(|frames| frames.len() > 1 && frames.contains(&tile.texture))
    {
        return uv;
    }
    let (u0, u1, v0, v1) = uv;
    // Half a source pixel avoids atlas bleed without moving any world edge.
    let du = (u1 - u0) / (SOURCE_TILE_HEIGHT * 2.0);
    let dv = (v1 - v0) / (SOURCE_TILE_HEIGHT * 2.0);
    (u0 + du, u1 - du, v0 + dv, v1 - dv)
}

fn rock_platform_corner_clips(
    cells: &[&VisualTile],
    shapes: &[CellShape],
    geometry: &GridGeometry,
    column: usize,
    row: usize,
) -> [bool; 4] {
    let height = shapes[row * geometry.width + column].surface_height(geometry.tile_height);
    let continues = |column: isize, row: isize| {
        if column < 0
            || row < 0
            || column >= geometry.width as isize
            || row >= geometry.height as isize
        {
            // The published viewport edge is unknown continuation, never an
            // authored outer corner.
            return true;
        }
        let source = &cells[row as usize * geometry.width + column as usize].source;
        let index = row as usize * geometry.width + column as usize;
        matches!(source.tileset_id.as_ref(), "johto" | "johto_modern")
            && source.metatile_id == 0x0a
            && (shapes[index].surface_height(geometry.tile_height) - height).abs() < f32::EPSILON
    };
    let north = continues(column as isize, row as isize - 1);
    let south = continues(column as isize, row as isize + 1);
    let west = continues(column as isize - 1, row as isize);
    let east = continues(column as isize + 1, row as isize);
    [
        !north && !west,
        !north && !east,
        !south && !west,
        !south && !east,
    ]
}

fn append_rock_platform_top(
    mesh: &mut SurfaceMeshData,
    bounds: [f32; 4],
    height: f32,
    uv: (f32, f32, f32, f32),
    subtile_column: u8,
    subtile_row: u8,
    corner_clips: [bool; 4],
    shade: [f32; 4],
) {
    const CLIP: f32 = 4.0;
    let [x0, x1, z0, z1] = bounds;
    let (u0, u1, v0, v1) = uv;
    let um = (u0 + u1) * 0.5;
    let vm = (v0 + v1) * 0.5;
    let vertices: Vec<([f32; 3], [f32; 2])> = match (subtile_column, subtile_row) {
        (0, 0) if corner_clips[0] => vec![
            ([x0 + CLIP, height, z0], [um, v0]),
            ([x0, height, z0 + CLIP], [u0, vm]),
            ([x0, height, z1], [u0, v1]),
            ([x1, height, z1], [u1, v1]),
            ([x1, height, z0], [u1, v0]),
        ],
        (3, 0) if corner_clips[1] => vec![
            ([x0, height, z0], [u0, v0]),
            ([x0, height, z1], [u0, v1]),
            ([x1, height, z1], [u1, v1]),
            ([x1, height, z0 + CLIP], [u1, vm]),
            ([x1 - CLIP, height, z0], [um, v0]),
        ],
        (0, 3) if corner_clips[2] => vec![
            ([x0, height, z0], [u0, v0]),
            ([x0, height, z1 - CLIP], [u0, vm]),
            ([x0 + CLIP, height, z1], [um, v1]),
            ([x1, height, z1], [u1, v1]),
            ([x1, height, z0], [u1, v0]),
        ],
        (3, 3) if corner_clips[3] => vec![
            ([x0, height, z0], [u0, v0]),
            ([x0, height, z1], [u0, v1]),
            ([x1 - CLIP, height, z1], [um, v1]),
            ([x1, height, z1 - CLIP], [u1, vm]),
            ([x1, height, z0], [u1, v0]),
        ],
        _ => {
            append_top_shaded(mesh, bounds, height, uv, shade);
            return;
        }
    };
    append_polygon(mesh, &vertices, [0.0, 1.0, 0.0], shade);
}

fn append_top_shaded(
    mesh: &mut SurfaceMeshData,
    bounds: [f32; 4],
    height: f32,
    uv: (f32, f32, f32, f32),
    shade: [f32; 4],
) {
    let [x0, x1, z0, z1] = bounds;
    let (u0, u1, v0, v1) = uv;
    append_quad(
        mesh,
        [
            [x0, height, z0],
            [x0, height, z1],
            [x1, height, z1],
            [x1, height, z0],
        ],
        [0.0, 1.0, 0.0],
        [[u0, v0], [u0, v1], [u1, v1], [u1, v0]],
        shade,
    );
}

fn append_solid_quad(
    mesh: &mut SurfaceMeshData,
    positions: [[f32; 3]; 4],
    normal: [f32; 3],
    color: [f32; 4],
) {
    append_quad(mesh, positions, normal, [[0.0, 0.0]; 4], color);
}

fn append_polygon(
    mesh: &mut SurfaceMeshData,
    vertices: &[([f32; 3], [f32; 2])],
    normal: [f32; 3],
    color: [f32; 4],
) {
    debug_assert!(vertices.len() >= 3);
    for index in 1..vertices.len() - 1 {
        let [origin, current, next] = [vertices[0], vertices[index], vertices[index + 1]];
        // Terrain consumers process faces in four-vertex groups. Encode each
        // fan triangle as a quad whose second triangle is degenerate so the
        // chamfer does not disturb that contract.
        append_quad(
            mesh,
            [origin.0, current.0, next.0, origin.0],
            normal,
            [origin.1, current.1, next.1, origin.1],
            color,
        );
    }
}

fn append_quad(
    mesh: &mut SurfaceMeshData,
    positions: [[f32; 3]; 4],
    normal: [f32; 3],
    uvs: [[f32; 2]; 4],
    color: [f32; 4],
) {
    append_quad_colors(mesh, positions, normal, uvs, [color; 4]);
}

fn append_quad_colors(
    mesh: &mut SurfaceMeshData,
    positions: [[f32; 3]; 4],
    normal: [f32; 3],
    uvs: [[f32; 2]; 4],
    colors: [[f32; 4]; 4],
) {
    let base = u32::try_from(mesh.positions.len()).expect("MVP terrain vertex count fits u32");
    mesh.positions.extend(positions);
    mesh.normals.extend([normal; 4]);
    mesh.uvs.extend(uvs);
    mesh.colors.extend(colors);
    mesh.indices
        .extend([base, base + 1, base + 2, base, base + 2, base + 3]);
}

fn solid_color(kind: SolidKind, direction: Direction) -> [f32; 4] {
    let base = match kind {
        SolidKind::Building => [0.43, 0.36, 0.27],
        SolidKind::Tree => [0.20, 0.32, 0.18],
        SolidKind::Rock => [0.32, 0.27, 0.22],
        SolidKind::Ship => [0.30, 0.38, 0.43],
        SolidKind::FlatCard => [0.38, 0.34, 0.27],
        SolidKind::Prop => [0.38, 0.34, 0.27],
        SolidKind::CutTree => [0.20, 0.32, 0.14],
        SolidKind::Bank => [0.30, 0.25, 0.18],
        SolidKind::Flower => [0.34, 0.42, 0.20],
        SolidKind::Grass => [0.20, 0.38, 0.16],
        SolidKind::Fence => [0.34, 0.34, 0.30],
    };
    let shade = direction_shade(direction);
    [base[0] * shade, base[1] * shade, base[2] * shade, 1.0]
}

fn direction_shade(direction: Direction) -> f32 {
    match direction {
        Direction::North => 0.68,
        Direction::South => 0.96,
        Direction::West => 0.76,
        Direction::East => 0.86,
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum TerrainMeshError {
    InvalidVisualFrame(crystal_render_api::VisualWorldFrameError),
    InactiveFrame,
    GridTooLarge,
    DuplicateTile {
        column: u32,
        row: u32,
    },
    MissingTile {
        column: u32,
        row: u32,
    },
    MissingGroundSample {
        column: u32,
        row: u32,
        tile_index: u16,
    },
    MissingMaskImage {
        column: u32,
        row: u32,
    },
    InvalidMaskImage {
        column: u32,
        row: u32,
    },
    InvalidTrainDoorSource,
}

include!("mesh/regression_tests.rs");

#[cfg(test)]
#[path = "mesh/cutaway_tests.rs"]
mod cutaway_tests;

#[cfg(test)]
#[path = "mesh/reveal_batch_tests.rs"]
mod reveal_batch_tests;

/// Complete furniture claims shared with the scenery mesher. Coordinates use
/// source-grid cells, so camera motion cannot start or stop a sitting animation.
pub(crate) fn seating_surfaces(
    frame: &VisualWorldFrame,
    profiles: Option<&crate::live_profiles::Document>,
) -> Vec<crate::seating::Seat> {
    seating_surfaces_with_candidate_guard(frame, profiles, true)
}
fn seating_surfaces_with_candidate_guard(
    frame: &VisualWorldFrame,
    profiles: Option<&crate::live_profiles::Document>,
    guard: bool,
) -> Vec<crate::seating::Seat> {
    let width = frame.grid_size.x as usize;
    let height = frame.grid_size.y as usize;
    if width == 0 || height == 0 {
        return Vec::new();
    }
    let mut cells = vec![None; width * height];
    for tile in &frame.tiles {
        if tile.column < frame.grid_size.x && tile.row < frame.grid_size.y {
            cells[tile.row as usize * width + tile.column as usize] = Some(tile);
        }
    }
    let Some(cells) = cells.into_iter().collect::<Option<Vec<_>>>() else {
        return Vec::new();
    };
    let geometry = GridGeometry {
        width,
        height,
        tile_width: frame.tile_size.x,
        tile_height: frame.tile_size.y,
        origin_x: 0.,
        origin_z: 0.,
    };
    let benches = park_bench_placements(&cells, &geometry);
    let interior_candidate =
        !guard || modeled_interiors::has_seating_source_candidate(&frame.map_id, &cells, profiles);
    drop(crate::loading_trace::span(
        "actor.seating.source_candidates",
        || {
            serde_json::json!({
                "map":frame.map_id.as_ref(),"interior_candidate":interior_candidate,
                "bench_placements":benches.len(),"skipped_full_resolver":!interior_candidate,
            })
        },
    ));
    let mut seats = Vec::new();
    let interiors = if interior_candidate {
        modeled_interiors::resolve(&frame.map_id, &cells, &geometry, profiles)
    } else {
        Vec::new()
    };
    for p in &interiors {
        let source = &cells[p.row * width + p.column].source;
        if let Some(height) = p.seat_height_pixels(&frame.map_id, source) {
            let yaw = if let Some(facing) = modeled_interiors::chair_table_facing(
                p,
                &interiors,
                modeled_interiors::chair_source_phase(p, source),
            ) {
                [
                    0.,
                    std::f32::consts::FRAC_PI_2,
                    std::f32::consts::PI,
                    -std::f32::consts::FRAC_PI_2,
                ][facing as usize]
            } else if source.tileset_id.as_ref() == "gate" {
                match source.metatile_id {
                    0x32 => -std::f32::consts::FRAC_PI_2,
                    0x35 => std::f32::consts::FRAC_PI_2,
                    _ => 0.,
                }
            } else if frame.map_id.as_ref() == "EarlsPokemonAcademy"
                && source.tileset_id.as_ref() == "lab"
                && source.metatile_id == 0x16
                && p.kind == crate::interior_models::ModelKind::LinkSeat
            {
                std::f32::consts::PI
            } else {
                0.
            };
            let rects = modeled_interiors::store_bench_seat_rects(&frame.map_id, p, source)
                .map(Vec::from)
                .unwrap_or_else(|| {
                    vec![[
                        p.column as f32,
                        p.row as f32,
                        p.width as f32,
                        p.height as f32,
                    ]]
                });
            for rect in rects {
                seats.push(crate::seating::Seat {
                    rect,
                    height: height * frame.tile_size.y / 8.,
                    yaw: matches!(
                        p.kind,
                        crate::interior_models::ModelKind::Chair
                            | crate::interior_models::ModelKind::LinkSeat
                            | crate::interior_models::ModelKind::StationBench
                    )
                    .then_some(yaw),
                });
            }
        }
    }
    // Empty routes/rooms must not initialize the entire exterior model catalog
    // merely to compute a seat height that will never be used.
    if benches.is_empty() {
        return seats;
    }
    static BENCH_CUSHION: std::sync::OnceLock<(f32, f32)> = std::sync::OnceLock::new();
    let &(cushion_height, model_height) = BENCH_CUSHION.get_or_init(|| {
        let bench = crate::exterior_models::model(crate::exterior_models::Kind::ParkBench);
        let cushion =
            crate::seating::cushion_height(&bench.surface.positions, &bench.surface.indices)
                .unwrap_or(bench.max[1]);
        ((cushion - bench.min[1]) * 1.5, bench.max[1] - bench.min[1])
    });
    // Keep the original multiplication/division order, including its f32 bits.
    let bench_height = cushion_height * frame.tile_size.y / model_height;
    for p in benches {
        seats.push(crate::seating::Seat {
            rect: [p.column as f32, p.row as f32, p.width as f32, 2.],
            height: bench_height,
            yaw: Some(0.),
        });
    }
    seats
}

#[cfg(test)]
mod kanto_native_ground_tests {
    use super::*;
    #[test]
    fn kanto_flower_animation_refresh_stays_on_the_raised_lawn() {
        let sources = [(0x0a, 0x2c), (0x74, 0x03)]
            .map(|(b, t)| {
                let mut s = super::tests::source_with_tile(b, 1, 1, t);
                s.tileset_id = "kanto".into();
                s
            })
            .to_vec();
        let mut f = super::tests::frame(2, 1, sources);
        f.jump_ledges = vec![crystal_render_api::VisualJumpLedge {
            start: bevy::prelude::IVec2::new(0, 2),
            end: bevy::prelude::IVec2::new(4, 2),
            descent: bevy::prelude::IVec2::Y,
        }]
        .into();
        let (_, mesh) = build_animated_flowers(&f, &Assets::<Image>::default(), &[]).unwrap();
        let bevy::mesh::VertexAttributeValues::Float32x3(positions) =
            mesh.attribute(Mesh::ATTRIBUTE_POSITION).unwrap()
        else {
            panic!("positions");
        };
        assert!(!positions.is_empty());
        let rise = crate::profile::JUMP_LEDGE_HEIGHT * f.tile_size.y / SOURCE_TILE_HEIGHT;
        assert!(positions.iter().all(|p| p[1] >= rise - 0.001));
        assert!(positions.iter().any(|p| p[1] > rise + 0.1));
    }

    #[test]
    fn johto_flower_refresh_retains_connected_lawn_height_without_lifting_forest_blooms() {
        for (map, family) in [("NewBarkTown", "johto"), ("GoldenrodCity", "johto_modern")] {
            let sources = [(family, 5), (family, 3), ("forest", 5), ("forest", 3)]
                .map(|(family, tile)| {
                    let mut s = super::tests::source_with_tile(2, 1, 1, tile);
                    s.tileset_id = family.into();
                    s
                })
                .to_vec();
            let mut f = super::tests::frame(4, 1, sources);
            f.map_id = map.into();
            f.jump_ledges = vec![crystal_render_api::VisualJumpLedge {
                start: bevy::prelude::IVec2::new(0, 2),
                end: bevy::prelude::IVec2::new(4, 2),
                descent: bevy::prelude::IVec2::Y,
            }]
            .into();
            let mut forest_before = None;
            for forest_map in [false, true] {
                if forest_map {
                    f.map_id = "IlexForest".into();
                }
                let (_, mesh) =
                    build_animated_flowers(&f, &Assets::<Image>::default(), &[]).unwrap();
                let bevy::mesh::VertexAttributeValues::Float32x3(points) =
                    mesh.attribute(Mesh::ATTRIBUTE_POSITION).unwrap()
                else {
                    panic!("flower positions")
                };
                let rise = crate::profile::JUMP_LEDGE_HEIGHT * f.tile_size.y / SOURCE_TILE_HEIGHT;
                for (column, expected) in [(1, if forest_map { 0. } else { rise }), (3, 0.)] {
                    let x = (column as f32 - 2.) * f.tile_size.x;
                    let selected = points
                        .iter()
                        .filter(|p| p[0] > x && p[0] < x + f.tile_size.x)
                        .collect::<Vec<_>>();
                    assert!(!selected.is_empty());
                    if column == 3 {
                        let actual = selected.iter().map(|p| **p).collect::<Vec<_>>();
                        if let Some(before) = &forest_before {
                            assert_eq!(&actual, before, "forest bloom vertices remain exact");
                        } else {
                            forest_before = Some(actual);
                        }
                    }
                    let base = selected.iter().map(|p| p[1]).fold(f32::INFINITY, f32::min);
                    assert!(
                        (base - expected).abs() < 0.001,
                        "{map} forest_map={forest_map} column={column}: {base} != {expected}"
                    );
                    assert!(
                        selected
                            .iter()
                            .all(|p| p[1] <= expected + f.tile_size.y * 0.65 + 0.001)
                    );
                }
            }
        }
    }

    #[test]
    #[ignore = "requires a completed external CRYSTAL_RENDER_TEST_PACK"]
    fn external_outdoor_cutouts_keep_available_native_ground_donors() {
        let loaded = crystal_assets::read_loaded_verified_compiled_game_pack(
            std::env::var("CRYSTAL_RENDER_TEST_PACK").unwrap(),
        )
        .unwrap();
        let pack = loaded.pack();
        let mut maps = 0;
        let mut cutouts = 0;
        let mut deferred = 0;
        for (name, module) in &pack.data().maps {
            let family = &module.attributes.tileset_name;
            if !matches!(family.as_str(), "johto" | "johto_modern" | "kanto")
                || !new_bark::ordinary_lawn_map(name)
            {
                continue;
            }
            let width = module.attributes.width as usize * 4;
            let height = module.attributes.height as usize * 4;
            let layout = &pack.runtime_files()[&format!("data/tilesets/{family}_metatiles.bin")];
            let mut sources = Vec::new();
            for y in 0..height {
                for x in 0..width {
                    let block = module.blocks[y / 4 * (width / 4) + x / 4];
                    sources.push(VisualTileSource {
                        tileset_id: family.as_str().into(),
                        metatile_id: block,
                        subtile_column: (x % 4) as u8,
                        subtile_row: (y % 4) as u8,
                        tile_index: layout[block as usize * 16 + y % 4 * 4 + x % 4] as u16,
                    });
                }
            }
            let f = super::tests::frame(width as u32, height as u32, sources);
            let cells = f.tiles.iter().collect::<Vec<_>>();
            let shapes = cells
                .iter()
                .map(|t| shape_for_source_on_map(name, &t.source))
                .collect::<Vec<_>>();
            let grounds = GroundSamples::new(&cells, &shapes);
            for (i, shape) in shapes.iter().enumerate() {
                if let CellShape::Cutout {
                    ground_tile_index, ..
                } = shape
                {
                    // Buoys and other specialized producers can request water,
                    // which this generic dry-ground helper has never supplied.
                    // Require every formerly available dry-ground donor to
                    // remain available in its native atlas.
                    let before = if family == "kanto" {
                        cells.iter().zip(&shapes).position(|(cell, shape)| {
                            cell.source.tile_index == *ground_tile_index
                                && matches!(
                                    shape,
                                    CellShape::Flat
                                        | CellShape::PlaneAt { height: 0. }
                                        | CellShape::RaisedTop {
                                            solid: SolidKind::Bank,
                                            ..
                                        }
                                )
                        })
                    } else {
                        authored_ground_cell(&cells, &shapes, *ground_tile_index)
                    };
                    // A full map omits the connected map/apron donors used by
                    // real chunks. An already absent donor proves no regression
                    // here; native connected captures exercise those contexts.
                    if before.is_none() {
                        deferred += 1;
                        continue;
                    }
                    let donor = grounds
                        .ground(*ground_tile_index, &cells[i].source)
                        .unwrap_or_else(|| {
                            panic!(
                                "{name} lacks same-family ground at {},{}",
                                i % width,
                                i / width
                            )
                        });
                    assert_eq!(cells[donor].source.tileset_id, cells[i].source.tileset_id);
                    cutouts += 1;
                }
            }
            maps += 1;
        }
        println!(
            "verified {maps} native outdoor maps, {cutouts} available ground donors; {deferred} cells already defer to connected/specialized context"
        );
        assert!(
            maps >= 50 && cutouts > 1000,
            "{maps} maps and {cutouts} cutouts"
        );
    }

    #[test]
    fn johto_cutouts_and_flower_refresh_use_their_own_flat_atlas_ground() {
        for family in ["johto", "johto_modern"] {
            let foreign = if family == "johto" {
                "johto_modern"
            } else {
                "johto"
            };
            let mut sources = vec![];
            for (family, block, tile) in [
                (foreign, 1, 5),
                (family, 0x68, 5),
                (family, 2, 5),
                (family, 4, 3),
            ] {
                let mut source = super::tests::source_with_tile(block, 0, 0, tile);
                source.tileset_id = family.into();
                sources.push(source);
            }
            let f = super::tests::frame(4, 1, sources);
            let cells = f.tiles.iter().collect::<Vec<_>>();
            let shapes = [
                CellShape::Flat,
                CellShape::RaisedTop {
                    height: 16.,
                    solid: SolidKind::Bank,
                },
                CellShape::Flat,
                CellShape::Cutout {
                    ground_tile_index: 5,
                    solid: SolidKind::Flower,
                },
            ];
            let grounds = GroundSamples::new(&cells, &shapes);
            assert_eq!(grounds.ground(5, &cells[3].source), Some(2));
            assert_eq!(
                GroundSamples::new(&cells[..2], &shapes[..2]).ground(5, &cells[3].source),
                Some(1)
            );
            assert!(
                GroundSamples::new(&cells[..1], &shapes[..1])
                    .ground(5, &cells[3].source)
                    .is_none()
            );
            let mut forest = cells[3].source.clone();
            forest.tileset_id = "forest".into();
            assert_eq!(grounds.ground(5, &forest), Some(0));
            let (_, mesh) = build_animated_flowers(&f, &Assets::<Image>::default(), &[]).unwrap();
            let Some(bevy::mesh::VertexAttributeValues::Float32x3(positions)) =
                mesh.attribute(Mesh::ATTRIBUTE_POSITION)
            else {
                panic!("flower positions");
            };
            assert!(!positions.is_empty());
            assert!(
                positions
                    .iter()
                    .all(|p| p[1] >= 0. && p[1] <= f.tile_size.y * 0.65 + 0.001)
            );
        }
    }

    #[test]
    fn kanto_cutouts_use_flat_same_atlas_ground_instead_of_remote_bank_caps() {
        let sources = [(0x07, 0x2c), (0x0a, 0x2c), (0x74, 0x03)]
            .map(|(b, t)| {
                let mut s = super::tests::source_with_tile(b, 0, 0, t);
                s.tileset_id = "kanto".into();
                s
            })
            .to_vec();
        let f = super::tests::frame(3, 1, sources);
        let cells = f.tiles.iter().collect::<Vec<_>>();
        let shapes = [
            CellShape::RaisedTop {
                height: 6.,
                solid: SolidKind::Bank,
            },
            CellShape::Flat,
            CellShape::Cutout {
                ground_tile_index: 0x2c,
                solid: SolidKind::Flower,
            },
        ];
        assert_eq!(authored_ground_cell(&cells, &shapes, 0x2c), Some(0));
        let grounds = GroundSamples::new(&cells, &shapes);
        assert_eq!(grounds.ground(0x2c, &cells[2].source), Some(1));
        let mut legacy = cells[2].source.clone();
        legacy.tileset_id = "forest".into();
        assert_eq!(grounds.ground(0x2c, &legacy), Some(0));
        let mut changed = f.tiles.clone();
        changed[1].source.tileset_id = "johto".into();
        assert_eq!(
            GroundSamples::new(&changed.iter().collect::<Vec<_>>(), &shapes)
                .ground(0x2c, &cells[2].source),
            Some(0)
        );
        assert!(
            GroundSamples::new(&[&changed[1]], &shapes[1..2])
                .ground(0x2c, &cells[2].source)
                .is_none()
        );
    }
}

pub(crate) fn pond_support_correction(
    frame: &VisualWorldFrame,
    cell: bevy::prelude::UVec2,
    foot: bevy::prelude::Vec2,
    resolved: &[f32],
) -> f32 {
    enclosed_ponds::support_correction(frame, cell, foot, resolved)
}

#[cfg(test)]
#[path = "mesh/distant_background_tests.rs"]
mod distant_background_tests;
