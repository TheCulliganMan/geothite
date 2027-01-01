//! Minnesota's classic outdoor artwork. Animated frames and clipped priority
//! masks always come from the pack, including in the seasonal landscapes.

mod bridges;
mod canopy;
mod cascade;
mod cave_mouth;
mod city_trees;
mod countryside;
mod crossing;
mod dockyard;
mod fairgrounds;
mod north_civic;
mod fishing;
mod garden;
mod grove;
mod lakeside;
mod lake_verge;
mod harbor;
mod lake;
mod lake_lip;
mod loobit;
mod landscape;
mod mankato;
mod minneapolis;
mod motion;
mod pier;
mod prairie;
mod scenery;
mod seasons;
mod ship;
mod st_paul;
pub(super) mod stone_steps;
mod surface;
mod understory;
mod urban_signs;
mod waysides;
mod urban_fences;
mod urban_benches;
pub(super) mod wildlife;
mod winter;
mod winter_streets;
mod snow_meadow;
mod snow_trail;
mod world_art_south;
mod shore_terrace;
mod ely_rim;
mod rapids_quay;
mod northern_floor;
mod regional_trails;
mod regional_meadows;
mod regional_canopies;
mod shiner_crowns;
mod shore_stunted_spruce;
mod farm_round_stones;
mod staples_barrier;
mod regional_grass;
mod regional_crop;
mod regional_gravel;
mod boundary_rock_faces;
mod preserve_floor;
mod basin_cliff;
mod route20_islands;
mod bridge_approaches;
mod lakewalk;
mod trail_clues;
mod trestles;
mod shore_walk;
mod swim_lines;
pub(super) mod stcloud_causeway;
mod r18_buoy;
mod stair_landings;
mod regional_flowers;
mod r20_buoy;
mod park_rim;
mod mille_rim;
mod leech_boulder;
mod boundary_pier;
mod snow_ledge;
mod tall_tale_rock;
mod duluth_terrace;
mod shiner_winter;
mod marais_rocks;
mod itasca_marker;
mod north_shore_pebbles;
mod ely_entrance_snow;
mod native_mushroom;
mod native_gravel;

// The final source-space place painter must not restamp a legacy furrow
// on the already-authenticated winter Red River floor treatment.
pub(super) fn red_river_winter_palette(time: &str) -> Option<Palette> {
    world_art_south::red_river_winter_palette(time)
}
mod dynamic_ice;
mod pond_rim;
mod r3_ornamental_pond;
mod r18_corner;
/// The fixed map-space pressure fracture field, also used by the blocked
/// rocks and rushes embedded in the actual frozen Preserve lakes.
pub(super) fn lake_ice_chart(name: &str) -> [i32;2] { world_art_south::chart_origin(name) }
pub(super) fn lake_ice_pixel([x,y]: [i32;2], night: bool) -> [u8;3] {
    dynamic_ice::palette(night)[usize::from(dynamic_ice::ink(x,y))]
}
mod ice_shacks;
#[cfg(test)]
pub(super) fn regional_flower_native_proof(map:&str,env:&str,x:i32,y:i32,time:&str)->Option<[[u8;3];3]>{regional_flowers::proof(map,env,x,y,time)}
#[cfg(test)]
pub(super) fn basin_cliff_proof(map:&str,g:u8,x:i32,y:i32)->Option<([u8;64],[[u8;3];2])>{basin_cliff::proof(map,g,x,y)}
#[cfg(test)]
pub(super) fn boundary_rock_face_proof(map:&str,g:u8,x:i32,y:i32,time:&str)->Option<([u8;64],[u8;64],[[u8;3];2])>{boundary_rock_faces::proof(map,g,x,y,time)}
#[cfg(test)]
pub(super) fn regional_gravel_native_proof(map:&str,env:&str,x:i32,y:i32)->[u8;64]{regional_gravel::proof(map,env,x,y)}
#[cfg(test)]
pub(super) fn regional_private_grass_glyph_proof(bank:&str,g:u8)->bool{regional_grass::proof_private_glyph(bank,g)}
#[cfg(test)]
pub(super) fn regional_crop_native_proof(map:&str,g:u8,x:i32,y:i32,time:&str)->Option<([u8;64],Palette)>{regional_crop::proof(map,g,x,y,time)}
#[cfg(test)]
pub(super) fn regional_grass_native_proof(map:&str,env:&str,x:i32,y:i32,time:&str)->Option<([u8;64],[[u8;3];3])>{regional_grass::proof(map,env,x,y,time)}
#[cfg(test)]
pub(super) fn regional_private_canopy_proof(bank:&str,g:[u8;4])->bool{regional_canopies::proof_private(bank,g)}
#[cfg(test)]
pub(super) fn regional_canopy_proof_source(bank:&str,roles:&[String],layout:&[u8])->bool{regional_canopies::proof_source(bank,roles,layout)}
#[cfg(test)]
pub(super) fn regional_canopy_proof_palette(map:&str,env:&str,time:&str)->Option<Palette>{regional_canopies::proof_palette(map,env,time)}
#[cfg(test)]
pub(super) fn regional_meadow_proof_ink(map:&str,env:&str,x:i32,y:i32,time:&str)->Option<(u8,[[u8;3];3])>{regional_meadows::proof(map,env,x,y,time)}
#[cfg(test)]
pub(super) fn regional_trail_proof_ink(map:&str,x:i32,y:i32,time:&str)->Option<(u8,[[u8;3];2])>{regional_trails::proof_ink(map,x,y,time)}
#[cfg(test)]
pub(super) fn northern_floor_proof_colors(map:&str,x:i32,y:i32,time:&str)->Option<[[u8;3];2]> {
    northern_floor::proof_colors(map,x,y,time)
}

use std::borrow::Cow;

use super::outdoor_weather_policy::Ground;

pub(super) use bridges::{Crossings, prairie_craft, valley_craft};
pub(super) use canopy::Canopy;
pub(super) use harbor::HarborView;
pub(super) use loobit::Loobit;
pub(super) use motion::{Motion, animate};
pub(super) use surface::Surface;
pub(super) use world_art_south::RochesterJoin;

use super::{
    BattleTransitionTile, CLASSIC_SCROLL_TILES_X, Palette, ResolvedRenderSource, seasonal_palette,
};

type Color = [u8; 3];

/// Shore fragments share the snow shelf's clock lighting.
pub(super) fn winter_rock(time: &str) -> Palette {
    landscape::Light::for_time(time)
        .unwrap_or(landscape::Light::Day)
        .illuminate(winter::ROCK)
}

// These are the shared native RGB555 banks after expansion. Match whole
// ramps, so a private tree, sign or cliff that borrows the same palette slot
// keeps its own art.
const GREEN: Palette = [[181, 255, 82], [99, 206, 8], [41, 115, 0], [57; 3]];
const DAY: Color = [222, 255, 222];
const DAWN: Color = [231, 255, 132];
const PINE: [Color; 3] = [[148, 196, 108], [54, 127, 82], [25, 69, 58]];
const WATER: Palette = [[255; 3], [66, 99, 255], [8, 33, 255], [57; 3]];
const NIGHT_GREEN: Palette = [[123, 115, 198], [66, 107, 156], [0, 90, 107], [0; 3]];

const ORCHARD: [Color; 3] = [[207, 218, 116], [104, 153, 73], [51, 91, 61]];
const MAPLE: [Color; 3] = [[232, 184, 78], [185, 100, 53], [95, 54, 50]];
const BERRY: [Color; 3] = [[255, 199, 133], [205, 76, 71], [112, 43, 60]];
const CEDAR: [Color; 3] = [[119, 185, 151], [59, 126, 105], [27, 72, 73]];
const BARK: [Color; 3] = [[219, 178, 146], [152, 96, 85], [81, 57, 59]];
const BIRDHOUSE: [Color; 3] = [[243, 213, 155], [192, 140, 79], [76, 52, 55]];
const LEAVES: [Color; 3] = [[226, 225, 122], [76, 157, 87], [26, 70, 61]];
const NIGHT_BOUGH: Color = [57, 90, 140];
const NIGHT_SHADE: Color = [24, 41, 82];

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum Pattern {
    Meadow,
    Trail,
    Gravel,
    Forest,
    Flower,
    Harvest,
    Other,
}

// The same atlas address can be part of a cliff on a different sheet.
// Check the ink coverage of the three repeating ground patterns as well
// as their addresses. Do this once per sheet, never per map placement.
fn pattern(bank: &str, forest: &[u8], glyph: usize, tile: &BattleTransitionTile) -> Pattern {
    if forest.contains(&(glyph as u8)) {
        return Pattern::Forest;
    }
    if glyph == 3 {
        return Pattern::Flower;
    }
    if matches!(
        (bank, glyph),
        ("mn_prairie_kanto", 0x80..=0x82) | ("mn_prairie_headwaters", 0x35 | 0x5b)
    ) {
        return Pattern::Harvest;
    }
    let mut counts = [0_u8; 4];
    for &ink in &tile.indices {
        counts[usize::from(ink)] += 1;
    }
    match (glyph, counts) {
        (0x01 | 0x05 | 0x2c | 0x35, [37, 24, 3, 0] | [30, 30, 4, 0]) => Pattern::Meadow,
        (0x06 | 0x39 | 0x41, [58, 6, 0, 0]) => Pattern::Trail,
        (0x11 | 0x3c | 0x48, [7, 47, 10, 0]) => Pattern::Gravel,
        _ => Pattern::Other,
    }
}

fn palette(pattern: Pattern, source: Palette, morning: bool) -> Option<Palette> {
    let lawn = [181, 239, 132];
    let ink = match source {
        // Short steps for the checkerboard on open ground. Reserve the
        // strong green silhouettes for encounter grass and tree outlines.
        GREEN | [DAY | DAWN, [99, 206, 8], [41, 115, 0], [57, 57, 57]] => match pattern {
            Pattern::Meadow => [lawn, [165, 222, 115], [115, 198, 99], [33, 74, 57]],
            Pattern::Forest => [[140, 214, 115], [107, 189, 90], [49, 132, 74], [24, 74, 57]],
            _ => [lawn, [115, 206, 82], [49, 132, 74], [24, 66, 57]],
        },
        [DAY | DAWN, [255, 156, 198], [247, 82, 49], [57, 57, 57]]
            if pattern == Pattern::Flower =>
        {
            [lawn, [255, 198, 165], [247, 82, 82], [123, 49, 66]]
        }
        [DAY | DAWN, [173, 173, 173], [107, 107, 107], [57, 57, 57]] => {
            let fleck = if pattern == Pattern::Trail {
                [231, 214, 173]
            } else {
                [214, 189, 148]
            };
            [[255, 247, 206], fleck, [148, 123, 107], [74, 57, 66]]
        }
        [DAY | DAWN, [198, 148, 57], [165, 123, 24], [57, 57, 57]] => {
            if pattern == Pattern::Gravel {
                [
                    [239, 198, 115],
                    [222, 165, 82],
                    [198, 140, 74],
                    [82, 57, 57],
                ]
            } else {
                [
                    [255, 222, 148],
                    [222, 165, 82],
                    [173, 107, 66],
                    [82, 57, 57],
                ]
            }
        }
        _ => return None,
    };
    // Warm the morning light in RGB555, one step per channel.
    Some(if morning {
        ink.map(|[r, g, b]: Color| {
            [((r >> 3) + 1).min(31), (g >> 3) - 1, (b >> 3) - 1].map(|v| (v << 3) | (v >> 2))
        })
    } else {
        ink
    })
}

fn field_palette(pattern: Pattern, source: Palette, time: &str) -> Option<Palette> {
    if source[1..] == PINE {
        // Private evergreen inks don't inherit the shared clock palette.
        return Some(match time {
            "morn" | "morning" => [source[0], [189, 222, 99], [74, 156, 74], [33, 82, 57]],
            "nite" | "night" => [source[0], [107, 156, 181], NIGHT_BOUGH, NIGHT_SHADE],
            _ => [source[0], [148, 214, 107], [57, 148, 90], [24, 82, 66]],
        });
    }
    if matches!(time, "nite" | "night") {
        // These authored foregrounds bypass the native clock bank. Light
        // the shared outdoor sheet once, including the backing sampled by
        // scenery cutouts. Ink zero already has the map's night color.
        let [ground, a, b, c] = source;
        // The tree drawings share their second ink with the square behind
        // the crown. Continue the conifer midtone and shadow across seams.
        match [a, b, c] {
            ORCHARD => return Some([ground, [126, 163, 162], NIGHT_BOUGH, NIGHT_SHADE]),
            MAPLE => return Some([ground, [173, 135, 145], NIGHT_BOUGH, NIGHT_SHADE]),
            CEDAR => return Some([ground, [94, 150, 167], NIGHT_BOUGH, NIGHT_SHADE]),
            LEAVES => return Some([ground, [133, 162, 142], [66, 108, 123], NIGHT_SHADE]),
            BERRY => return Some([ground, [173, 140, 160], [125, 78, 109], NIGHT_SHADE]),
            BARK | BIRDHOUSE => {
                let mut colors = landscape::Light::Night.illuminate(source);
                colors[0] = ground;
                return Some(colors);
            }
            _ => {}
        }
        return match source {
            NIGHT_GREEN => Some(match pattern {
                Pattern::Meadow => [
                    [115, 156, 189],
                    [99, 140, 181],
                    [74, 115, 156],
                    [24, 33, 74],
                ],
                Pattern::Forest => [[99, 140, 181], [82, 115, 156], [41, 74, 123], [24, 41, 82]],
                _ => [[115, 156, 189], [74, 123, 165], [33, 74, 115], [16, 33, 66]],
            }),
            [[123, 115, 198], [90, 90, 156], [57, 57, 99], [0, 0, 0]] => Some([
                [165, 156, 214],
                [123, 115, 173],
                [82, 74, 132],
                [33, 33, 66],
            ]),
            _ => None,
        };
    }
    if source == WATER {
        return Some([
            [115, 198, 247],
            [90, 189, 239],
            [49, 148, 222],
            [41, 66, 132],
        ]);
    }
    // Harvest grass borrows the text bank, whose first two inks are
    // identical. Separate the straw and grain only on those field tiles.
    if pattern == Pattern::Harvest && source[0] == source[1] {
        return Some([[255, 239, 132], [239, 189, 74], [148, 90, 33], [82, 49, 49]]);
    }
    palette(pattern, source, matches!(time, "morn" | "morning"))
}

// Preserve the snowline, ice and seasonal clock lighting. Mixed banks
// have both snow and thawed grass along the North Shore.
fn winter_palette(pattern: Pattern, source: Palette) -> Option<Palette> {
    match source {
        [base, [239, 255, 255], [90, 140, 132], [41, 74, 66]] => {
            Some([base, [173, 222, 222], [82, 148, 148], [41, 82, 90]])
        }
        [
            [239, 255, 255],
            [173, 173, 173],
            [107, 107, 107],
            [57, 57, 57],
        ] if pattern == Pattern::Trail => Some([source[0], [173, 198, 222], source[2], source[3]]),
        [
            [239, 255, 255] | DAY,
            [198, 148, 57],
            [165, 123, 24],
            [57, 57, 57],
        ] if pattern == Pattern::Gravel => Some([
            [247, 214, 156],
            [206, 165, 107],
            [181, 132, 82],
            [82, 57, 57],
        ]),
        WATER => Some([
            [148, 222, 247],
            [99, 198, 239],
            [57, 140, 206],
            [41, 66, 123],
        ]),
        GREEN if pattern == Pattern::Meadow => Some([
            [165, 222, 173],
            [148, 206, 165],
            [107, 181, 140],
            [33, 82, 82],
        ]),
        GREEN => Some([[165, 222, 173], [99, 181, 132], [41, 115, 99], [24, 66, 74]]),
        _ => None,
    }
}

/// Use the same authored glyphs and winter/thaw boundary as the ground art.
/// The actor layer caches this table while the player stays on the map.
pub(super) fn track_surfaces(
    bank: &str,
    time: &str,
    tiles: &[BattleTransitionTile],
) -> Vec<Option<super::field_life::ground::Track>> {
    use super::field_life::ground::Track;
    use landscape::Surface;

    if seasonal_palette::is_winter(bank) {
        return winter::surfaces(bank, time, tiles)
            .into_iter()
            .map(|kind| matches!(kind, Surface::Snow | Surface::Trail).then_some(Track::Snow))
            .collect();
    }
    tiles
        .iter()
        .enumerate()
        .map(|(glyph, tile)| {
            if bank == "mn_prairie_kanto" {
                match prairie::surface(glyph, tile) {
                    Surface::Soil => return Some(Track::Mud),
                    Surface::Road => return Some(Track::Sand),
                    _ => {}
                }
            }
            matches!(
                pattern(bank, &[], glyph, tile),
                Pattern::Trail | Pattern::Gravel
            )
            .then_some(Track::Sand)
        })
        .collect()
}

fn outdoors(map: &str, environment: Option<&str>) -> bool {
    map.starts_with("Mn") && matches!(environment, Some("TOWN" | "ROUTE" | "FOREST"))
}

/// Buildings sample this same sheet for the grass and stone between roofs.
pub(super) struct Sheet<'a> {
    pub(super) tiles: Cow<'a, [BattleTransitionTile]>,
    minneapolis: Option<minneapolis::Streets<'a>>,
    fairgrounds: Option<fairgrounds::Grounds<'a>>,
    north_civic: Option<north_civic::Art<'a>>,
    meadow: Option<usize>,
    lake: Option<u8>,
    superior: Option<lake::superior::Coast<'a>>,
    masked_water: bool,
    garden: Option<landscape::Light>,
    mankato: Option<landscape::Light>,
    woods: Option<(landscape::Light, scenery::Field<'a>)>,
    verge: Option<lake_verge::Art<'a>>,
    snow: bool,
    ground_ink: Vec<Option<u8>>,
    landscape: Option<landscape::Landscape<'a>>,
    south: Option<world_art_south::Art<'a>>,
    northern_floor: Option<northern_floor::Art<'a>>,
    regional_trails: Option<regional_trails::Art<'a>>,
    regional_meadows: Option<regional_meadows::Art<'a>>,
    regional_canopies: Option<regional_canopies::Art<'a>>,
    shiner_crowns:Option<shiner_crowns::Art<'a>>,
    shore_stunted_spruce:Option<shore_stunted_spruce::Art>,
    staples_barrier:Option<staples_barrier::Art>,
    regional_grass: Option<regional_grass::Art<'a>>,
    regional_crop: Option<regional_crop::Art<'a>>,
    regional_gravel: Option<regional_gravel::Art<'a>>,
    boundary_rock_faces: Option<boundary_rock_faces::Art<'a>>,
    preserve: Option<preserve_floor::Floor>,
    basin_cliff: Option<basin_cliff::Art<'a>>,
    shore_terrace: Option<shore_terrace::Art<'a>>,
    rapids_quay: Option<rapids_quay::Art<'a>>,
    route20_islands: Option<route20_islands::Art<'a>>,
    bridge_approaches: Option<bridge_approaches::Art>,
    lakewalk: Option<lakewalk::Overlook>,
    trestles: Option<trestles::Art<'a>>,
    shore_walk: Option<shore_walk::Walks>,
    swim_lines: Option<swim_lines::Course>,
    regional_flowers: Option<regional_flowers::Art<'a>>,
    st_paul: Option<st_paul::Streets<'a>>,
    steps: Option<stone_steps::Flights>,
    mouths: Vec<cave_mouth::Mouth>,
    snow_paving: Option<winter_streets::Native<'a>>,
    urban_signs: Option<urban_signs::Signs>,
    waysides: Option<waysides::Signs>,
    trail_clues: Option<trail_clues::Clues>,
    urban_fences: Option<urban_fences::Fences>,
    urban_benches: Option<urban_benches::Benches>,
}

impl<'a> Sheet<'a> {
    fn native(tiles: &'a [BattleTransitionTile]) -> Self {
        Self {
            tiles: Cow::Borrowed(tiles),
            minneapolis: None,
            fairgrounds: None,
            north_civic: None,
            meadow: None,
            lake: None,
            superior: None,
            masked_water: false,
            garden: None,
            mankato: None,
            woods: None,
            verge: None,
            preserve: None,
            snow: false,
            ground_ink: Vec::new(),
            landscape: None,
            south: None,
            northern_floor: None,
            regional_trails: None,
            regional_meadows: None,
            regional_canopies: None,
            shiner_crowns:None,
            shore_stunted_spruce:None,
            staples_barrier:None,
            regional_grass: None,
            regional_crop: None,
            regional_gravel: None,
            boundary_rock_faces: None,
            basin_cliff: None,
            shore_terrace: None,
            rapids_quay: None,
            route20_islands: None,
            bridge_approaches: None,
            lakewalk: None,
            trestles: None,
            shore_walk: None,
            swim_lines: None,
            regional_flowers: None,
            st_paul: None,
            steps: None,
            mouths: Vec::new(),
            snow_paving: None,
            urban_signs: None,
            waysides: None,
            trail_clues: None,
            urban_fences: None,
            urban_benches: None,
        }
    }
}

pub(super) fn sheet<'a>(
    source: &ResolvedRenderSource<'a>,
    tiles: &'a [BattleTransitionTile],
    layout: &'a [u8],
    ground: Ground,
) -> Sheet<'a> {
    if source.map.map_name.starts_with("Mn")
        && source.map.attributes.environment.as_deref() == Some("WATER")
    {
        let mut water = Sheet::native(tiles);
        water.lake = (source.art_key.time_of_day != "dark"
            && tiles
                .get(lake::GLYPH as usize)
                .is_some_and(lake::native_water))
        .then_some(lake::GLYPH);
        return water;
    }
    if !outdoors(
        &source.map.map_name,
        source.map.attributes.environment.as_deref(),
    ) {
        let mut classic=Sheet::native(tiles);
        classic.basin_cliff=basin_cliff::Art::new(source,layout,tiles);
        return classic;
    }
    let mut classic = outdoor_sheet(
        &source.tileset.tileset_id,
        &source.art_key.time_of_day,
        tiles,
        layout,
    );
    classic.snow = ground == Ground::Snow;
    classic.superior = lake::superior::Coast::new(source, layout, classic.snow);
    classic.shore_terrace=shore_terrace::Art::new(source,layout,classic.snow);
    classic.rapids_quay=rapids_quay::Art::new(source,layout,classic.snow);
    classic.route20_islands=route20_islands::Art::new(source,layout,classic.snow);
    classic.urban_fences = urban_fences::Fences::new(source, tiles, layout, classic.snow);
    classic.urban_benches = urban_benches::Benches::new(source, tiles, layout, classic.snow);
    classic.landscape = landscape::Landscape::new(source, tiles, layout, classic.snow);
    classic.st_paul = st_paul::Streets::new(source, classic.snow);
    classic.fairgrounds = fairgrounds::Grounds::new(source, classic.snow);
    if source.map.map_name == "MnMankato"
        && source
            .map
            .events
            .warps
            .get(8)
            .is_some_and(|w| w.target_map == "MN_MANKATO_STONE_HOUSE")
    {
        classic.mankato = landscape::Light::for_time(&source.art_key.time_of_day);
    }
    if source.map.map_name == "MnR04C00R00"
        && source.tileset.tileset_id == "mn_river_park"
        && source.map.blocks.get(10 * 28 + 7) == Some(&0x19)
    {
        classic.garden = landscape::Light::for_time(&source.art_key.time_of_day);
    }
    classic.steps = stone_steps::Flights::new(source, tiles, layout, classic.snow);
    classic.woods = grove::northwoods(source)
        .map(|light| (light, scenery::Field { map: source.map, tileset: source.tileset }));
    if let Some((light, _)) = &classic.woods {
        classic.verge = lake_verge::Art::new(source, layout, &classic.tiles, *light, classic.snow);
    }
    classic.mouths = cave_mouth::entrances(source, classic.snow);
    classic.minneapolis = minneapolis::Streets::new(source, &classic.tiles, layout, classic.snow);
    classic.snow_paving = classic.snow.then(|| winter_streets::Native::new(source, layout)).flatten();
    // The farm's flower underlay shares its ground with the hand-drawn straw.
    if let Some(meadow) = classic.meadow
        && let Some(colors) = classic
            .landscape
            .as_ref()
            .and_then(landscape::Landscape::meadow)
    {
        classic.tiles.to_mut()[meadow].palette = colors;
    }
    if let Some(light) = landscape::Light::for_time(&source.art_key.time_of_day) {
        seasons::apply(&mut classic, tiles, &source.tileset.tileset_id, ground, light);
    }
    if let Some(colors) = regional_flowers::thaw_beds_dormant_night(source, layout, tiles, ground) {
        classic.tiles.to_mut()[3].palette = colors;
    }
    if let Some(landscape) = &classic.landscape {
        landscape.cabin_ground(&mut classic.tiles);
    }
    classic.south = world_art_south::Art::new(source, layout, &classic.tiles, classic.snow);
    classic.waysides = waysides::Signs::new(source, layout, classic.snow);
    classic.trail_clues = trail_clues::Clues::new(source, layout, &classic.tiles, classic.snow);
    classic.urban_signs =
        urban_signs::Signs::new(source, tiles, layout, classic.snow, classic.south.as_ref());
    classic.northern_floor = northern_floor::Art::new(source, layout, tiles, ground);
    classic.regional_trails = regional_trails::Art::new(source, layout, tiles, &classic.tiles, ground);
    classic.regional_meadows = regional_meadows::Art::new(source, layout, tiles, ground);
    classic.regional_canopies = regional_canopies::Art::new(source, layout, &classic.tiles, tiles, ground);
    classic.shore_stunted_spruce=shore_stunted_spruce::Art::new(source,tiles,layout,classic.snow);
    classic.staples_barrier=staples_barrier::Art::new(source,tiles,layout,classic.snow);
    classic.shiner_crowns=shiner_crowns::Art::new(source,layout,classic.snow);
    classic.regional_grass = regional_grass::Art::new(source, layout, tiles, ground);
    classic.regional_crop = regional_crop::Art::new(source, layout, tiles, ground);
    classic.regional_gravel = regional_gravel::Art::new(source, layout, tiles, ground);
    classic.boundary_rock_faces = boundary_rock_faces::Art::new(source,layout,tiles,ground);
    classic.bridge_approaches = bridge_approaches::Art::new(source, layout, tiles, ground);
    classic.lakewalk = lakewalk::Overlook::new(source, layout, classic.snow);
    classic.trestles = trestles::Art::new(source, layout, classic.snow);
    classic.shore_walk = shore_walk::Walks::new(source, layout, classic.snow);
    classic.swim_lines = swim_lines::Course::new(source, layout);
    classic.regional_flowers = regional_flowers::Art::new(source, layout, tiles, ground);
    classic.north_civic = north_civic::Art::new(source, layout, &classic.tiles, classic.snow);
    classic.preserve = classic.meadow.and_then(|index| {
        preserve_floor::Floor::new(source, ground, &classic.tiles[index])
    });
    classic
}

fn outdoor_sheet<'a>(
    bank: &str,
    time: &str,
    tiles: &'a [BattleTransitionTile],
    layout: &[u8],
) -> Sheet<'a> {
    let mut classic = Sheet::native(tiles);
    if time == "dark" {
        return classic;
    }
    classic.lake = if bank == "mn_mothlight_exterior" {
        super::mothlight_water_glyph(layout)
    } else {
        Some(lake::GLYPH)
    }
    .filter(|&glyph| {
        tiles
            .get(usize::from(glyph))
            .is_some_and(lake::native_water)
    });
    classic.masked_water = bank == "mn_r18_shore";
    let winter = seasonal_palette::is_winter(bank);
    // Block 05 uses the lightest ink between the trees on the shared
    // forest sheets. Other sheets reuse those slots for different objects.
    let forest = layout
        .get(80..96)
        .filter(|block| {
            block.starts_with(&[0x1e, 0x1f, 0x1e, 0x1f]) && block.ends_with(&[0x3e, 0x3f])
        })
        .unwrap_or_default();
    classic.ground_ink.resize(tiles.len(), None);
    for (i, tile) in tiles.iter().enumerate() {
        let pattern = pattern(bank, forest, i, tile);
        let colors = if winter {
            winter_palette(pattern, tile.palette)
        } else {
            field_palette(pattern, tile.palette, time)
        };
        if let Some(colors) = colors {
            classic.tiles.to_mut()[i].palette = colors;
            if matches!(tile.palette, GREEN | NIGHT_GREEN) {
                match pattern {
                    Pattern::Meadow => classic.meadow = Some(i),
                    // Dense forest already contains its own stippled shade.
                    // Only open corners of the field drawings expose lawn.
                    Pattern::Other if [0, 7, 56, 63].iter().any(|&p| tile.indices[p] == 0) => {
                        classic.ground_ink[i] = Some(0);
                    }
                    _ => {}
                }
            } else if tile.palette[1..] == PINE {
                classic.ground_ink[i] = Some(0);
            }
        }
    }
    if let Some(meadow) = classic.meadow {
        mark_ground(layout, tiles, meadow, &mut classic.ground_ink);
    }
    classic
}

fn mark_ground(
    layout: &[u8],
    tiles: &[BattleTransitionTile],
    meadow: usize,
    ground: &mut [Option<u8>],
) {
    let m = meadow as u8;
    let flower_bed = [m, m, m, m, m, 3, m, 3, 3, m, 3, m, m, m, m, m];
    for block in layout.as_chunks::<16>().0 {
        // Night flowers keep their native petal colours. Verify the flower
        // bed on this sheet before filling the holes in its animated frames.
        if *block == flower_bed && ground.len() > 3 {
            ground[3] = Some(0);
            continue;
        }
        // Both orientations of the limestone foot end in a 16px strip of
        // ink one with a dark lip. Match the entire pair in the bottom row
        // so ordinary green fills and leaves keep their ink.
        for pair in block[12..].as_chunks::<2>().0 {
            let [left, right] = pair.map(usize::from);
            let (Some(a), Some(b)) = (tiles.get(left), tiles.get(right)) else {
                continue;
            };
            if !matches!(a.palette, GREEN | NIGHT_GREEN) || a.palette != b.palette {
                continue;
            }
            if a.indices[8..] != [1; 56] || b.indices[8..] != [1; 56] {
                continue;
            }
            if (a.indices[..8] == [2, 2, 2, 2, 2, 1, 1, 1] && b.indices[..8] == [1; 8])
                || (a.indices[..8] == [1; 8] && b.indices[..8] == [1, 1, 1, 2, 2, 2, 2, 2])
            {
                ground[left] = Some(1);
                ground[right] = Some(1);
            }
        }
    }
}

#[derive(Clone, Copy)]
pub(super) struct Paint<'a> {
    slot: usize,
    fill: Fill<'a>,
}

#[derive(Clone, Copy)]
enum Fill<'a> {
    Tile,
    Lake(lake::Ripples, lake::WaterMask),
    MaskedLake(lake::Ripples, lake::WaterMask, &'a BattleTransitionTile),
    IceHole([i32; 2], Palette),
    Meadow(u8, &'a BattleTransitionTile),
    Cave(&'a [Color; 64]),
    Trees(lakeside::Tile),
    Verge(&'a lake_verge::Art<'a>, [i32; 2], lake_verge::Layer),
    Street(minneapolis::Ground),
}

impl<'a> Paint<'a> {
    /// Keep the original wave inks separate from the four-color battle
    /// approximation of a cell that also contains the hull or rigging.
    pub(super) fn masked_lake(
        slot: usize,
        position: [i32; 2],
        wet: u64,
        frame: &'a BattleTransitionTile,
    ) -> Self {
        Self {
            slot,
            fill: Fill::MaskedLake(lake::Ripples::at(position), lake::WaterMask::ship(wet), frame),
        }
    }
}

/// The 16px collision quadrant is the unit of water/ice, including fishing holes.
// The long Ely inlet's solid BUOY donor ring is an authored granite
// shoreline, not a line of floating swimming-pool markers. Authenticate
// the actual reconstructed parcel and exact native two-bit source shape.
fn ely_rock_rim(source:&ResolvedRenderSource<'_>,position:[i32;2],block:u16,glyph:u8,raw:&str,layout:Option<&[u8]>,frame:&mut BattleTransitionTile,frozen:bool,dimensional:bool)->bool {
    use crystal_render_api::ely_shore_rim as rim;
    let [x,y]=position;
    let map=source.map;
    if (map.attributes.width,map.attributes.height)!=(39,38)||raw!="BUOY"||frame.priority_from_row.is_some()
        || !rim::site(&map.map_name,&source.tileset.tileset_id,x,y,block,glyph.into())
        || source.tileset.palette_map.get(usize::from(glyph))!=Some(&3)
        || map.blocks.get((y.div_euclid(4)*i32::from(map.attributes.width)+x.div_euclid(4))as usize)!=Some(&block)
        || frame.indices!=rim::SOURCE_MASK.map(|v|v-b'0')
        || layout.is_some_and(|l|rim::recipe(block).is_none_or(|r|l.get(usize::from(block)*16..usize::from(block)*16+16)!=Some(r.as_slice())))
    {return false;}
    let Some(light)=landscape::Light::for_time(&source.art_key.time_of_day)else{return false;};
    let night=matches!(source.art_key.time_of_day.as_str(),"nite"|"night");
    let bed=if frozen {dynamic_ice::palette(night)[0]} else {if night{[59,103,147]}else{[91,162,189]}};
    frame.palette=light.illuminate(if frozen {[[187,222,237],[235,244,242],[151,166,174],[77,95,111]]}
        else {[[91,162,189],[184,175,151],[125,130,119],[67,83,83]]});
    frame.palette[0]=bed;
    frame.indices = if dimensional { [0;64] } else { ely_rim::indices(source,x,y) };
    true
}

/// Draw at map-global pixel coordinates so the surface doesn't crawl when scrolling.
pub(super) fn seasonal_water_paint<'a>(
    source: &ResolvedRenderSource<'_>,
    phase: crystal_core::northstar::winter_water::Phase,
    snow: bool,
    slot: usize, block: u16, sub_x: usize, sub_y: usize, glyph: u8, position: [i32; 2],
    layout: &[u8], frame: &mut BattleTransitionTile,
) -> Option<Paint<'a>> {
    use crystal_core::northstar::winter_water as winter;
    use crystal_core::world::{collision::permissions, map::TilePosition};
    let name = source.map.map_name.as_str();
    if !winter::seasonal_water_map(name) || phase == winter::Phase::Native {
        return None;
    }
    let raw = super::tileset_collision_tokens(source.tileset, block)?.get(sub_y / 2 * 2 + sub_x / 2)?.as_str();
    if block == 0x28 && raw == "WALL"
        && pond_rim::boulder(source, position, glyph, layout, frame, snow)
    {
        return Some(Paint { slot, fill: Fill::Tile });
    }
    if ely_rock_rim(source,position,block,glyph,raw,Some(layout),frame,phase.frozen(),false) {
        return Some(Paint{slot,fill:Fill::Tile});
    }
    let permission = match raw {
        "WATER" => permissions::WATER,
        "WATER_21" => permissions::WATER_21,
        "ICE" | "ICE_23" => permissions::ICE,
        "ICE_2B" => permissions::ICE_2B,
        _ => 0xff,
    };
    let p = TilePosition::new((position[0].div_euclid(2)) as i16,(position[1].div_euclid(2)) as i16);
    let night = source.art_key.time_of_day == "nite" || source.art_key.time_of_day == "night";
    // Exact gameplay-owned footprint, only during the shared frozen phase.
    // A real fishing hole is never replaced by a roof or a cosmetic object.
    if phase.frozen() && winter::seasonal_raw_at(name, p, permission)
        && !winter::ice_hole(name,p,source.map.attributes.width*2,source.map.attributes.height*2)
        && let Some(origin)=winter::ice_shack_origin(name,p)
        && let Some(glyph)=ice_shacks::glyph(position,origin)
    {
        ice_shacks::paint(frame,glyph,ice_shacks::variant(origin),night);
        return Some(Paint { slot, fill: Fill::Tile });
    }
    let ice = dynamic_ice::palette(night);
    let water = if night { [[90,149,183],[63,119,165],[42,88,143],[29,67,114]] }
        else { [[148,216,244],[95,184,225],[49,145,208],[34,113,178]] };
    // A surfer can keep the lake open in snowy weather. Only the bank
    // follows the ground season. The water follows the live lake phase.
    if raw == "BUOY"
        && frame.priority_from_row.is_none()
        && let Some(bank) = lake_lip::Bank::at(source, layout, block)
        && bank.meets_lake(name, position, glyph)
    {
        if glyph != 0x14 {
            let light = landscape::Light::for_time(&source.art_key.time_of_day)?;
            lake_lip::stone(frame, glyph, position, light, snow);
        } else if phase.frozen() {
            frame.palette = ice;
            bank.ice(name, position, frame);
        } else {
            frame.palette = water;
            frame.indices.fill(2);
            let fill = Fill::Lake(lake::Ripples::at(position), lake::WaterMask::OPEN);
            return Some(Paint { slot, fill });
        }
        return Some(Paint { slot, fill: Fill::Tile });
    }
    // These two actual dry movement squares carry diagonal decorative
    // water masks. In snow use the matching neighboring pressure ice, not
    // the summer animated water and bare grass. Do not freeze a real
    // fishing hole, an open channel, or change the FLOOR permission.
    if phase.frozen() && raw=="FLOOR" && glyph==0x6b
        && let Some(roles)=super::tileset_collision_tokens(source.tileset,block)
        && let Some(art)=layout.get(usize::from(block)*16..usize::from(block)*16+16)
        && source.tileset.palette_map.get(usize::from(glyph))==Some(&3)
        && r18_corner::authentic(name,&source.tileset.tileset_id,position,block,art,glyph,&roles,3)
        && frame.priority_from_row.is_none()
        && matches!(frame.palette[0],[222,255,222]|[231,255,132]|[123,115,198])
        && source.map.blocks.get((position[1].div_euclid(4)*i32::from(source.map.attributes.width)+position[0].div_euclid(4))as usize)==Some(&block)
        && let Some(mask)=lake::mille_lacs_mask(glyph,water)
        && (0..8).all(|y|(0..8).all(|x|mask.wet(x,y)==r18_corner::wet(x,y)))
        && let Some(left_block)=source.map.blocks.get((i32::from(p.y).div_euclid(2)*i32::from(source.map.attributes.width)+i32::from(p.x-1).div_euclid(2))as usize)
        && let Some(left_roles)=super::tileset_collision_tokens(source.tileset,*left_block)
        && left_roles.get((p.y.rem_euclid(2)*2+(p.x-1).rem_euclid(2))as usize).is_some_and(|r|r=="WATER")
        && winter::seasonal_raw_at(name,TilePosition::new(p.x-1,p.y),permissions::WATER)
        && !winter::ice_hole(name,TilePosition::new(p.x-1,p.y),source.map.attributes.width*2,source.map.attributes.height*2)
    {
        let chart=world_art_south::chart_origin(name);
        frame.palette=[if night{[101,112,204]}else{[213,228,239]},ice[0],ice[2],ice[1]];
        frame.indices=r18_corner::indices([(position[0]+chart[0])*8,(position[1]+chart[1])*8],dynamic_ice::ink);
        return Some(Paint{slot,fill:Fill::Tile});
    }
    // Route 3's fenced ornamental pool freezes visually, retaining the
    // real upper timber edge and lower marked buoy course. Neither is
    // a fishing opening or a new walkable access to the standing basin.
    if phase.frozen() && name=="MnR03C00R01"
        && let Some(roles)=super::tileset_collision_tokens(source.tileset,block)
        && let Some(art)=layout.get(usize::from(block)*16..usize::from(block)*16+16)
        && let Some(&palette)=source.tileset.palette_map.get(usize::from(glyph))
        && let Some(light)=landscape::Light::for_time(&source.art_key.time_of_day)
    {
        if raw=="WATER" && r3_ornamental_pond::top(name,&source.tileset.tileset_id,position,block,art,glyph,&roles,palette)
            && r3_ornamental_pond::paint_top(frame,light) {
            return Some(Paint{slot,fill:Fill::Tile});
        }
        if raw=="BUOY" && r3_ornamental_pond::lower(name,&source.tileset.tileset_id,position,block,art,glyph,&roles,palette)
            && r20_buoy::paint_original_stock(frame,light) {
            return Some(Paint{slot,fill:Fill::Tile});
        }
    }
    // The park pool edge uses actual WALL quadrants with some water art.
    // Preserve the stone perimeter and fence, but freeze the underlying
    // water glyph. Never change its original collision or sculpture.
    let park_edge = name == "MnR04C00R00" && phase.frozen() && raw == "WALL" && glyph == 0x14;
    // The lake's original 8a west bank contains BUOY collision with two
    // source glyphs: exposed granite and decorative water half of the
    // adjacent genuine seasonal basin. Freeze only this exact visual
    // counterpart of real frozen WATER; retain the original BUOY role.
    if phase.frozen() && raw=="BUOY" && sub_x<2
        && let Some(roles)=super::tileset_collision_tokens(source.tileset,block)
        && roles.iter().map(String::as_str).eq(["BUOY","WATER","BUOY","WATER"])
        && winter::seasonal_raw_at(name,TilePosition::new(p.x+1,p.y),permissions::WATER)
        && !winter::ice_hole(name,TilePosition::new(p.x+1,p.y),source.map.attributes.width*2,source.map.attributes.height*2)
        && r18_buoy::authentic(name,&source.tileset.tileset_id,layout,&source.tileset.palette_map,block,glyph,sub_x,sub_y)
        && r18_buoy::paint(frame,glyph,position,source.art_key.time_of_day.as_str(),world_art_south::chart_origin(name))
    {return Some(Paint{slot,fill:Fill::Tile});}

    if winter::seasonal_raw_at(name, p, permission) || park_edge {
        let hole = phase.frozen() && winter::ice_hole(name,p,source.map.attributes.width*2,source.map.attributes.height*2);
        // The original Ely pool uses six repeated straight concrete-looking
        // banks. Round just its authentic source shoreline; all water/ice
        // movement cells and both rod openings stay intact. Warm shallow
        // pixels remain on the continuous animated lake field.
        if name=="MnEly" && source.map.attributes.tileset_name=="mn_ely_snow" && !hole
            && crystal_core::northstar::winter_scenery::ely_pond_glyph(position[0],position[1],block,u16::from(glyph))
            && (0..8).any(|y|(0..8).any(|x|crystal_core::northstar::winter_scenery::ely_pond_depth((position[0]*8+x) as f32+0.5,(position[1]*8+y) as f32+0.5)<3.5))
        {
            let palette=if phase.frozen() {
                if night {[[134,160,194],[80,111,142],[123,178,210],[84,137,175]]}
                else {[[231,244,247],[122,157,172],[186,224,235],[128,183,215]]}
            } else if night {[[66,97,96],[94,108,105],[59,75,80],[148,167,173]]}
                else {[[161,197,106],[185,172,127],[112,126,119],[217,213,188]]};
            frame.palette=palette;
            let mut wet=0u64;
            for y in 0..8 { for x in 0..8 {
                let (gx,gy)=(position[0]*8+x as i32,position[1]*8+y as i32);
                let d=crystal_core::northstar::winter_scenery::ely_pond_depth(gx as f32+0.5,gy as f32+0.5);
                let speck=(gx*13+gy*17).rem_euclid(19);
                let i=y*8+x;
                frame.indices[i]=if phase.frozen() {
                    if d < -1.6 {0} else if d<0.7 {if speck<5{0}else{1}}
                    else if d<2.1 || speck==0 {3} else {2}
                } else if d>0.7 {
                    wet|=1u64<<i;
                    if d<2.4{1}else if speck<2{1}else{2}
                } else if d> -1.2 {2} else if speck<3 {3} else {if d< -3.2{0}else{1}};
            }}
            frame.priority_from_row=None;
            return Some(Paint{slot,fill:if phase.frozen(){Fill::Tile}
                else{Fill::Lake(lake::Ripples::at(position),lake::WaterMask::shoreline(wet,water))}})
        }
        // New town lake outlines use the original authored native granite
        // shore glyphs in some WATER quadrants. Keep them as frosted banks
        // rather than painting their vertical rock face flat ice. The open
        // hole (where present) is the same collision quantum and takes
        // precedence over the bank art.
        let shore = match name {
            "MnBrainerd" | "MnBemidji" | "MnMankato" | "MnRochester" | "MnMinneapolis" =>
                matches!(glyph, 0x3b | 0x3d | 0x4b..=0x4d | 0x5c | 0x5d),
            "MnEly" => matches!(glyph, 0x31 | 0x33 | 0x54),
            _ => false,
        } && source.tileset.palette_map.get(usize::from(glyph)).is_some_and(|p| p & 7 == 5);
        // Minneapolis's south bank hole shares a movement quadrant with
        // authentic stone-bank glyphs. The rod still targets the native WATER
        // quadrant, while the opening's lower water pixels stay blue; do not
        // erase the stone lip to make an artificial square in the quay.
        if phase.frozen() && (!hole || name=="MnMinneapolis") && shore {
            frame.palette = winter_rock(source.art_key.time_of_day.as_str());
            return Some(Paint { slot, fill: Fill::Tile });
        }
        // The rocks on a bar are painted over the surrounding lake.
        if !phase.frozen()
            && (raw == "WATER"
                || (raw == "BUOY" && matches!(block, 0x34 | 0x3a) && glyph == lake::GLYPH))
            && frame.priority_from_row.is_none()
            && source.tileset.tileset_id == "mn_boundary_safari"
            && (name == "MnBoundaryWaters" || name.starts_with("MnBoundarySafariC"))
            && lake::water_glyph(&source.tileset.palette_map, layout, block, position, glyph)
            && let Some(light) = landscape::Light::for_time(&source.art_key.time_of_day)
        {
            let (wave, palette) = lake::boundary::surface(source, layout, position, light);
            frame.palette = palette;
            return Some(Paint {
                slot,
                fill: Fill::Lake(wave, lake::WaterMask::OPEN),
            });
        }
        // Warm native water remains on the existing animated water sheet.
        if !phase.frozen() && matches!(permission, permissions::WATER | permissions::WATER_21) { return None; }
        // Authenticated outdoor seasonal legacy ponds share the same real winter
        // pressure-crack field as frozen water. Preserve the legacy art of
        // every other authored ice course and all permanent indoor puzzles.
        let legacy_pond = !hole
            && frame.priority_from_row.is_none()
            && dynamic_ice::legacy_seasonal_source(
                name, &source.tileset.tileset_id, layout, &source.tileset.palette_map,
                block, glyph, sub_x, sub_y, raw, &frame.indices,
            );
        if legacy_pond
            && let Some(fill) = pond_rim::edge(source, position, frame, phase.frozen(), snow, water, ice)
        {
            return Some(Paint { slot, fill });
        }
        if phase.frozen() && !hole && !park_edge && !legacy_pond && !matches!(permission, permissions::WATER | permissions::WATER_21) { return None; }
        // Former ice cells are real open water in the thaw. Use the regional
        // animated ripple field, not a uniform arithmetic stipple that repeats
        // visibly across the entire Rainy River basin. Native water already
        // uses this layer and keeps its existing bank artwork above.
        if !phase.frozen() {
            frame.palette = water;
            frame.indices.fill(2);
            frame.priority_from_row = None;
            return Some(Paint { slot, fill: Fill::Lake(lake::Ripples::at(position), lake::WaterMask::OPEN) });
        }
        frame.palette = if hole {
            if night { [ice[0],[65,88,133],[55,95,153],[26,55,98]] }
                else { [ice[0],[146,191,219],[95,184,225],[34,113,178]] }
        } else { ice };
        // World-space phase is shared by the connected numbered route
        // sections. Keep collision-local coordinates for the exact hole.
        let chart = world_art_south::chart_origin(name);
        for y in 0..8 {
            for x in 0..8 {
                let gx=position[0]*8+x as i32;
                let gy=position[1]*8+y as i32;
                let lx=gx.rem_euclid(16)-8;
                let ly=gy.rem_euclid(16)-8;
                let radius=lx*lx*3+ly*ly*5;
                let pattern=(gx*17+gy*31).rem_euclid(29);
                frame.indices[y*8+x]=if hole {
                    if radius<115 { if pattern<4 {2} else {3} }
                    else if radius<190 {1} else {0}
                } else {
                    dynamic_ice::ink(gx + chart[0]*8, gy + chart[1]*8)
                };
            }
        }
        if phase.frozen() && !hole {
            world_art_south::ice_edge(source, layout, position, frame);
            world_art_south::river_ice_edge(source, position, frame);
        }
        frame.priority_from_row = None;
        let fill = if hole {
            let origin = [(position[0] + chart[0]) * 8, (position[1] + chart[1]) * 8];
            Fill::IceHole(origin, ice)
        } else {
            Fill::Tile
        };
        return Some(Paint { slot, fill });
    }
    None
}
/// The expanded desktop camera sees padding beyond small rooms. Leave
/// connected rooms and all authored tiles inside the resolved map untouched.
pub(super) fn room_margin(
    source: &ResolvedRenderSource<'_>,
    x: i32,
    y: i32,
    slot: usize,
    tile: &mut BattleTransitionTile,
) -> Option<Paint<'static>> {
    if cfg!(all(feature = "standalone", not(target_arch = "wasm32")))
        && (x < 0 || y < 0 || x >= source.width || y >= source.height)
        && matches!(
            source.map.attributes.environment.as_deref(),
            Some("INDOOR" | "GATE")
        )
        && source.map.map_name.starts_with("Mn")
    {
        tile.palette = [[0; 3]; 4];
        return Some(Paint {
            slot,
            fill: Fill::Tile,
        });
    }
    None
}

impl Sheet<'_> {
    /// Resolve a static drawing at its source coordinates, even when it is
    /// being viewed across a connection from the neighbouring map.
    pub(super) fn place(
        &self,
        slot: usize,
        glyph: u8,
        block: u16,
        position: [i32; 2],
        animated: bool,
        frame: &mut BattleTransitionTile,
    ) -> Option<Paint<'_>> {
        if !animated
            && let Some(clues) = &self.trail_clues
            && clues.draw(position, block, glyph, frame)
        {
            return Some(Paint { slot, fill: Fill::Tile });
        }
        if !animated
            && let Some(signs) = &self.waysides
            && signs.draw(position, block, glyph, frame)
        {
            return Some(Paint { slot, fill: Fill::Tile });
        }
        if !animated && glyph == 0x58 && frame.priority_from_row.is_none()
            && let Some(course) = &self.swim_lines
            && let Some(water) = self.tiles.get(usize::from(lake::GLYPH))
            && let Some(mask) = course.draw(position, block, frame, water.palette)
        {
            let fill = Fill::Lake(lake::Ripples::at(position), mask);
            return Some(Paint { slot, fill });
        }
        if !animated
            && let Some(walk) = &self.shore_walk
            && walk.draw(position, frame)
        {
            return Some(Paint { slot, fill: Fill::Tile });
        }
        if let Some(coast) = &self.superior
            && let Some(fill) = coast.draw(position, block, glyph, frame)
        {
            return Some(Paint { slot, fill });
        }
        if !animated && self.lakewalk.as_ref().is_some_and(|walk| walk.draw(position, frame)) {
            return Some(Paint { slot, fill: Fill::Tile });
        }
        if !animated
            && let Some(bridge) = &self.trestles
            && let Some(water) = self.tiles.get(usize::from(lake::GLYPH))
            && let Some(mask) = bridge.channel(position, block, glyph, frame, water.palette)
        {
            let fill = Fill::Lake(lake::Ripples::at(position), mask);
            return Some(Paint { slot, fill });
        }
        if !animated
            && let Some(bridge) = &self.trestles
            && bridge.draw(position, block, glyph, frame)
        {
            return Some(Paint { slot, fill: Fill::Tile });
        }
        let mut painted = self.place_native(slot, glyph, block, position, animated, frame);
        if !animated && frame.priority_from_row.is_none()
            && let Some(art) = &self.verge
            && let Some(layer) = art.layer(position, block, glyph, painted.map(|p| p.fill))
        {
            art.project(position, layer, frame);
            return Some(Paint { slot, fill: Fill::Verge(art, position, layer) });
        }
        if let (Some(floor), Some(paint)) = (&self.preserve, &mut painted) {
            floor.finish(position, glyph, frame, paint);
        }
        // The round exposed post can legitimately have a separate meadow
        // underlay; preserve that underlay while replacing only its wood ink.
        if !animated && matches!(painted,None|Some(Paint{fill:Fill::Tile|Fill::Meadow(..),..}))
            && let Some(streets)=&self.snow_paving
            && streets.draw_north_timber(position,block,glyph,frame)
        {return painted.or(Some(Paint{slot,fill:Fill::Tile}));}
        if !animated && matches!(painted,None|Some(Paint{fill:Fill::Tile,..}))
            && let Some(streets)=&self.snow_paving
            && streets.draw_tall_tale_rock(position,block,glyph,frame)
        {return Some(Paint{slot,fill:Fill::Tile});}
        // Exact final legacy meadow art only: the existing dedicated artists
        // resolve first, including any entrance or house plot. Do not replace
        // a different fill (e.g. animated water, cave or grass underlay).
        if !animated && matches!(painted,None|Some(Paint{fill:Fill::Tile,..}))
            && let Some(streets)=&self.snow_paving
            && (streets.draw_farm_round_stone(position,block,glyph,frame) || streets.draw_cedar_plaza(position,block,glyph,frame) || streets.draw_meadow(position,block,glyph,frame) || streets.draw_trail(position,block,glyph,frame) || streets.draw_r18_pier(position,block,glyph,frame) || streets.draw_mille_rim(position,block,glyph,frame) || streets.draw_leech_boulder(position,block,glyph,frame) || streets.draw_boundary_bench(position,block,glyph,frame) || streets.draw_boundary_pier(position,block,glyph,frame) || streets.draw_winona_retaining(position,block,glyph,frame) || streets.draw_snow_ledge(position,block,glyph,frame) || streets.draw_duluth_pontoon(position,block,glyph,frame) || streets.draw_duluth_terrace(position,block,glyph,frame) || streets.draw_shiner_winter(position,block,glyph,frame) || streets.draw_native_mushroom(position,block,glyph,frame) || streets.draw_native_pier_alias(position,block,glyph,frame) || streets.draw_marais_rocks(position,block,glyph,frame) || streets.draw_itasca_marker(position,block,glyph,frame) || streets.draw_north_shore_pebbles(position,block,glyph,frame) || streets.draw_ely_entrance(position,block,glyph,frame) || streets.draw_native_gravel(position,block,glyph,frame) || streets.draw_r20_buoy(position,block,glyph,frame) || streets.draw_park_rim(position,block,glyph,frame))
        {return Some(Paint{slot,fill:Fill::Tile});}
        painted
    }

    // The LCD/Guide wrapper uses a continuous world-space drift. Voxel
    // swatches retain the original native placement rather than allocating
    // thousands of additional 8px materials in the bounded season cache.
    fn place_native(&self,slot:usize,glyph:u8,block:u16,position:[i32;2],animated:bool,
        frame:&mut BattleTransitionTile)->Option<Paint<'_>> {
        if !animated && self.staples_barrier.as_ref().is_some_and(|art|art.draw(position,block,glyph,frame)){return Some(Paint{slot,fill:Fill::Tile});}
        if !animated && self.shore_stunted_spruce.as_ref().is_some_and(|art|art.draw(position,block,glyph,frame)){return Some(Paint{slot,fill:Fill::Tile});}
        if !animated && self.shiner_crowns.as_ref().is_some_and(|art|art.draw(position,block,glyph,frame)){return Some(Paint{slot,fill:Fill::Tile});}
        if !animated && self.rapids_quay.as_ref().is_some_and(|art|art.draw(position,block,glyph,frame)){return Some(Paint{slot,fill:Fill::Tile});}
        if !animated && self.shore_terrace.as_ref().is_some_and(|art|art.draw(position,block,glyph,frame)){return Some(Paint{slot,fill:Fill::Tile});}
        if !animated && self.route20_islands.as_ref().is_some_and(|art|art.draw(position,block,glyph,frame)){return Some(Paint{slot,fill:Fill::Tile});}
        if !animated && self.basin_cliff.as_ref().is_some_and(|art|art.draw(position,block,glyph,frame)){return Some(Paint{slot,fill:Fill::Tile});}
        if let Some(civic) = &self.north_civic && !animated {
            if let Some(tile) = civic.trees(position, block, frame) {
                return Some(Paint { slot, fill: Fill::Trees(tile) });
            }
            if civic.draw(position, block, frame) {
                return Some(Paint { slot, fill: Fill::Tile });
            }
        }
        if let Some(grounds) = &self.fairgrounds
            && !animated
            && grounds.draw(position, block, frame)
        {
            return Some(Paint {
                slot,
                fill: Fill::Tile,
            });
        }
        if let Some(streets) = &self.st_paul
            && let Some(fill) = streets.draw(position, block, frame)
        {
            return Some(Paint { slot, fill });
        }
        if let Some(light) = self.mankato
            && !animated
            && mankato::draw(frame, position, block, light, self.snow)
        {
            return Some(Paint {
                slot,
                fill: Fill::Tile,
            });
        }
        if let Some(south) = &self.south
            && south.park(position, block, glyph, animated, frame)
        {
            return Some(Paint { slot, fill: Fill::Tile });
        }
        if let Some(light) = self.garden
            && !animated
            && garden::draw(frame, position, block, light, self.snow)
        {
            return Some(Paint {
                slot,
                fill: Fill::Tile,
            });
        }
        if let Some((light, field)) = &self.woods
            && block == 5
            && !animated
        {
            let tile = lakeside::draw(frame, position, *light, self.snow, |x, y| {
                field.block(x, y) == Some(block)
            });
            return Some(Paint { slot, fill: Fill::Trees(tile) });
        }
        if let Some(streets) = &self.minneapolis
            && !animated
            && let Some(fill) = streets.draw(position, block, frame)
        {
            return Some(Paint { slot, fill });
        }
        if !animated && self.urban_signs.as_ref().is_some_and(|signs| signs.draw(position,block,glyph,frame)) {
            return Some(Paint {slot,fill:Fill::Tile});
        }
        if !animated && self.urban_fences.as_ref().is_some_and(|fences| fences.draw(position,block,glyph,frame)) {
            return Some(Paint {slot,fill:Fill::Tile});
        }
        if !animated && self.urban_benches.as_ref().is_some_and(|benches| benches.draw(position,block,glyph,frame)) {
            return Some(Paint {slot,fill:Fill::Tile});
        }
        // The shared seasons pass supplies the native harvest pigments.
        // Vary those pigments per authentic wheat placement; base and clipped
        // priority layers receive the same unchanged source blade indices.
        if !animated && let Some(south) = &self.south
            && let Some(native) = self.tiles.get(usize::from(glyph))
            && south.winter_crop(position,block,glyph,native.palette,frame)
        {
            return Some(Paint { slot, fill: Fill::Tile });
        }
        // Standing crop art is clear-season only and exact to the two native
        // harvest donors; preserve both source holes and collision.
        if !animated && self.regional_crop.as_ref().is_some_and(|art|art.draw(position,block,glyph,frame)) {
            return Some(Paint {slot,fill:Fill::Tile});
        }
        let stair = !animated
            && self
                .steps
                .as_ref()
                .is_some_and(|steps| steps.draw(position, block, frame));
        if !animated && !stair && self.bridge_approaches.as_ref().is_some_and(|art|art.draw(position,block,glyph,frame)) {
            return Some(Paint {slot,fill:Fill::Tile});
        }
        // The Farm Road's authentic Kanto 0x39 and Red River's exact dry
        // Johto 06 trails are resampled by the southern ground artist below.
        // Give exactly those source owners their packed
        // snow on the original indices (and ordinary seasonal palette),
        // rather than accepting an already repainted tile. A failed probe
        // leaves the original frame and all dedicated owners untouched.
        if !animated && !stair
            && let Some(streets) = &self.snow_paving
            && (streets.prairie_trail_source(position, glyph)
                || self.south.as_ref().is_some_and(|art|
                    art.red_river_packed_trail_candidate(position,block,glyph)))
        {
            let mut native = frame.clone();
            let ordinary = self.apply(slot, glyph, &mut native);
            if matches!(ordinary, None | Some(Paint {fill:Fill::Tile,..}))
                && streets.draw_trail(position, block, glyph, &mut native)
            {
                *frame = native;
                return Some(Paint {slot, fill:Fill::Tile});
            }
        }
        if !stair && !animated
            && let Some(art) = &self.south
            && let Some(tile) = art.lake_trees(position, block, glyph, frame)
        {
            return Some(Paint { slot, fill: Fill::Trees(tile) });
        }
        let southern = !stair && self.south.as_ref().is_some_and(|south|
            south.draw(position,block,glyph,animated,frame));
        let mut terrain = if stair || southern
            || self
                .landscape
                .as_ref()
                .is_some_and(|landscape| landscape.draw(position, block, glyph, animated, frame))
        {
            Some(Paint {
                slot,
                fill: Fill::Tile,
            })
        } else {
            self.apply(slot, glyph, frame)
        };
        if !animated && !stair && !southern
            && self.northern_floor.as_ref().is_some_and(|art|art.draw(position,block,glyph,frame))
        {
            terrain=Some(Paint {slot,fill:Fill::Tile});
        }
        if !animated && !stair && !southern
            && self.regional_trails.as_ref().is_some_and(|art|art.draw(position,block,glyph,frame))
        { terrain=Some(Paint {slot,fill:Fill::Tile}); }
        if !animated && !stair && !southern
            && self.regional_meadows.as_ref().is_some_and(|art|art.draw(position,block,glyph,frame))
        { terrain=Some(Paint {slot,fill:Fill::Tile}); }
        if !animated && !stair && !southern
            && let Some(art) = &self.regional_canopies
            && let Some(fill) = art.draw(position, block, glyph, frame)
        {
            terrain = Some(Paint { slot, fill });
        }
        if !animated && !stair && !southern
            && self.regional_grass.as_ref().is_some_and(|art|art.draw(position,block,glyph,frame))
        {
            if terrain.is_none() {terrain=Some(Paint {slot,fill:Fill::Tile});}
        }
        if !animated && !stair && !southern
            && self.regional_gravel.as_ref().is_some_and(|art|art.draw(position,block,glyph,frame))
        { terrain=Some(Paint {slot,fill:Fill::Tile}); }
        if !animated && !stair && !southern
            && self.boundary_rock_faces.as_ref().is_some_and(|art|art.draw(position,block,glyph,frame)){
            terrain=Some(Paint{slot,fill:Fill::Tile});
        }
        if !stair && !southern && let Some(art)=&self.regional_flowers {
            if art.private() {
                if !animated && art.draw(position,block,glyph,frame) {
                    terrain=Some(Paint{slot,fill:Fill::Tile});
                }
            } else if matches!(terrain.as_ref(),Some(Paint{fill:Fill::Meadow(0,_),..})) {
                art.draw(position,block,glyph,frame);
            }
        }
        // Use the resolved wave frame and seasonal palette. Glints are tied
        // to the owning map, including when viewed across a connection.
        if animated && self.lake == Some(glyph) {
            return Some(Paint {
                slot,
                fill: Fill::Lake(lake::Ripples::at(position), lake::WaterMask::OPEN),
            });
        }
        if animated
            && self.masked_water
            && let Some(open) = self.lake
            && let Some(mask) = lake::mille_lacs_mask(glyph, self.tiles[usize::from(open)].palette)
        {
            return Some(Paint {
                slot,
                fill: Fill::Lake(lake::Ripples::at(position), mask),
            });
        }
        if !animated
            && let Some(pixels) = self
                .mouths
                .iter()
                .find_map(|mouth| mouth.draw(position, frame))
        {
            return Some(Paint {
                slot,
                fill: Fill::Cave(pixels),
            });
        }
        if !animated && !southern
            && let Some(streets) = &self.snow_paving
            && streets.draw(position, block, glyph, frame)
        {
            return Some(Paint { slot, fill: Fill::Tile });
        }
        terrain
    }

    /// Bind colour after resolving the animation, leaving the frame and its
    /// priority mask alone. A borrowed atlas may have custom room drawings.
    pub(super) fn apply(
        &self,
        slot: usize,
        glyph: u8,
        frame: &mut BattleTransitionTile,
    ) -> Option<Paint<'_>> {
        let Cow::Owned(tiles) = &self.tiles else {
            return None;
        };
        let i = usize::from(glyph);
        let mut palette = tiles[i].palette;
        let ground = self.ground_ink[i].zip(self.meadow.map(|id| &tiles[id]));
        if let Some((ink, meadow)) = ground {
            // Battle flashes have only four inks. Keep the base lawn colour
            // there and the full meadow texture on the scrolling surface.
            palette[usize::from(ink)] = meadow.palette[0];
        } else if palette == frame.palette {
            return None;
        }
        frame.palette = palette;
        Some(Paint {
            slot,
            fill: ground.map_or(Fill::Tile, |(ink, meadow)| Fill::Meadow(ink, meadow)),
        })
    }
}

/// The base and priority layers use identical inks. Keep the clipped alpha
/// mask in the latter, including the holes between individual grass blades.
pub(super) fn blit(slots: &[Paint<'_>], tiles: &[BattleTransitionTile], data: &mut [u8]) {
    let width = CLASSIC_SCROLL_TILES_X as usize;
    for &Paint { slot, fill } in slots {
        let tile = &tiles[slot];
        let verge = match fill {
            Fill::Verge(art, position, layer) => Some(art.pixels(position, layer, tile)),
            _ => None,
        };
        let left = slot % width * 8;
        let top = slot / width * 8;
        for (y, row) in tile.indices.as_chunks::<8>().0.iter().enumerate() {
            let start = ((top + y) * width * 8 + left) * 4;
            let (pixels, _) = data[start..start + 32].as_chunks_mut::<4>();
            for (x, (&ink, dst)) in row.iter().zip(pixels).enumerate() {
                if dst[3] != 0 {
                    if let Some(drawing) = &verge {
                        dst[..3].copy_from_slice(&drawing[y * 8 + x]);
                        continue;
                    }
                    let color = match fill {
                        Fill::IceHole([gx, gy], ice) if ink == 0 => {
                            ice[usize::from(dynamic_ice::ink(gx + x as i32, gy + y as i32))]
                        }
                        Fill::Lake(ripples, mask) if mask.wet(x, y) => {
                            ripples.color(x, y, ink, mask.palette(&tile.palette))
                        }
                        Fill::MaskedLake(ripples, wet, wave) => {
                            let i = y * 8 + x;
                            if !wet.wet(x, y) {
                                continue;
                            }
                            ripples.color(x, y, wave.indices[i], &wave.palette)
                        }
                        Fill::Cave(drawing) => drawing[y * 8 + x],
                        Fill::Trees(drawing) => drawing.color(x, y),
                        Fill::Street(ground) if ink == 0 => ground.color(x, y),
                        Fill::Meadow(clear, meadow) if ink == clear => {
                            meadow.palette[usize::from(meadow.indices[y * 8 + x])]
                        }
                        _ => tile.palette[usize::from(ink)],
                    };
                    dst[..3].copy_from_slice(&color);
                }
            }
        }
    }
}

#[cfg(feature = "voxel-view")]
#[derive(Default)]
pub(super) struct VisualSeasonCache {
    tiles: std::collections::HashMap<[u8;256], bevy::prelude::Handle<bevy::prelude::Image>>,
    previous_tiles: std::collections::HashMap<[u8;256], bevy::prelude::Handle<bevy::prelude::Image>>,
    thawed: [Option<std::sync::Arc<[bevy::prelude::Handle<bevy::prelude::Image>]>>;2],
}

#[cfg(feature = "voxel-view")]
impl VisualSeasonCache {
    /// A thawed native ice sheet borrows the actual four-frame water animation
    /// at the production field clock, even on Border Pines which intentionally
    /// has no generic animated tile registrations. Never add this to the LCD.
    pub(super) fn thaw_animation(&mut self, period:&str, tick:u64, root:&crystal_assets::AssetRoot,
        images:&mut bevy::prelude::Assets<bevy::prelude::Image>,
    )->anyhow::Result<(bevy::prelude::Handle<bevy::prelude::Image>,std::sync::Arc<[bevy::prelude::Handle<bevy::prelude::Image>]>)>{
        let night=usize::from(matches!(period,"nite"|"night"));
        if self.thawed[night].is_none(){
            let palette=if night==1{[[90,149,183],[63,119,165],[42,88,143],[29,67,114]]}
                else{[[148,216,244],[95,184,225],[49,145,208],[34,113,178]]};
            self.thawed[night]=Some(super::load_2bpp_animation_frames(&root.runtime_assets().join("gfx/tilesets/water/water.2bpp"),4,Some(&palette),images)?.into());
        }
        let frames=self.thawed[night].as_ref().expect("prepared four native phases");
        Ok((frames[((tick/22)%4) as usize].clone(),frames.clone()))
    }
    /// Paint the same native seasonal land pigment and classify the exact
    /// collision-backed freeze mask (including fishing holes) before meshing.
    /// This is only a visual projection and never writes map data.
    #[allow(clippy::too_many_arguments)]
    pub(super) fn project(&mut self, source: &ResolvedRenderSource<'_>, classic: &Sheet<'_>,
        frame: BattleTransitionTile, block:u16, sub_x:usize, sub_y:usize,
        glyph:u8, position:[i32;2], phase:crystal_core::northstar::winter_water::Phase,
        shape:&mut crystal_render_api::VisualTileSource, images:&mut bevy::prelude::Assets<bevy::prelude::Image>,
    ) -> Option<bevy::prelude::Handle<bevy::prelude::Image>> {
        let pixels = Self::pixels(
            source, classic, frame, block, sub_x, sub_y, glyph, position, phase, shape,
        )?;
        Some(self.swatch(pixels, images))
    }

    /// Compute a seasonal drawing without borrowing the live image collection.
    #[allow(clippy::too_many_arguments)]
    pub(super) fn pixels(
        source: &ResolvedRenderSource<'_>,
        classic: &Sheet<'_>,
        mut frame: BattleTransitionTile,
        block: u16,
        sub_x: usize,
        sub_y: usize,
        glyph: u8,
        position: [i32; 2],
        phase: crystal_core::northstar::winter_water::Phase,
        shape: &mut crystal_render_api::VisualTileSource,
    ) -> Option<[u8; 256]> {
        use crystal_core::northstar::winter_water as winter;
        use crystal_core::world::{collision::permissions, map::TilePosition};
        let name=source.map.map_name.as_str();
        if !outdoors(name,source.map.attributes.environment.as_deref()) {return None;}
        if position[0]<0 || position[1]<0 || position[0]>=source.width || position[1]>=source.height {return None;}
        let quadrants = super::tileset_collision_tokens(source.tileset, block)?;
        let raw = quadrants.get(sub_y / 2 * 2 + sub_x / 2)?.as_str();
        let permission=match raw {"WATER"=>permissions::WATER,"WATER_21"=>permissions::WATER_21,
            "ICE"|"ICE_23"=>permissions::ICE,"ICE_2B"=>permissions::ICE_2B,_=>0xff};
        let p=TilePosition::new((position[0]/2) as i16,(position[1]/2) as i16);
        // Around the Headwaters lakes a blocked half-tile contains both
        // granite and a strip of water. Carry the adjacent ice over just
        // that strip. The stone glyphs and BUOY collision stay in place.
        let frozen_margin = phase.frozen()
            && raw == "BUOY"
            && glyph == 0x14
            && matches!(block, 0x89..=0x8f)
            && source.tileset.tileset_id == "mn_outdoor_headwaters_stairs"
            && quadrants.iter().enumerate().any(|(i, kind)| {
                let wet = TilePosition::new(
                    p.x + (i % 2) as i16 - (sub_x / 2) as i16,
                    p.y + (i / 2) as i16 - (sub_y / 2) as i16,
                );
                kind == "WATER" && winter::standing_basin(name, wet)
            });
        let seasonal=phase!=winter::Phase::Native && winter::seasonal_raw_at(name,p,permission);
        let hole=phase.frozen() && seasonal && winter::ice_hole(name,p,source.map.attributes.width*2,source.map.attributes.height*2);
        let native_water=matches!(permission,permissions::WATER|permissions::WATER_21);
        if native_water && (!seasonal || !phase.frozen()) {return None;}
        // Preserve the sculpted stone banks and dry authored props. Only actual
        // flooded/open native quadrants receive the new surface identity.
        let shore=match name {"MnBrainerd"|"MnBemidji"|"MnMankato"|"MnRochester"=>matches!(glyph,0x3b|0x3d|0x4b..=0x4d|0x5c|0x5d),
            "MnEly"=>matches!(glyph,0x31|0x33|0x54),_=>false} && source.tileset.palette_map.get(usize::from(glyph)).is_some_and(|p| p&7==5);
        if ely_rock_rim(source,position,block,glyph,raw,None,&mut frame,phase.frozen(),true) {
            shape.tileset_id=(if phase.frozen(){crystal_render_api::ely_shore_rim::FROZEN}else{crystal_render_api::ely_shore_rim::OPEN}).into();
            shape.metatile_id=block;shape.tile_index=glyph.into();shape.subtile_column=sub_x as u8;shape.subtile_row=sub_y as u8;
        } else if seasonal && phase.frozen() && !hole
            && let Some(origin)=winter::ice_shack_origin(name,p)
            && let Some(glyph)=ice_shacks::glyph(position,origin)
        {
            let variant=ice_shacks::variant(origin);
            let night=matches!(source.art_key.time_of_day.as_str(),"nite"|"night");
            ice_shacks::paint(&mut frame,glyph,variant,night);
            // Presentation-only role: exact phase in the original complete
            // 4x4 visual footprint, not a new shared native block or collision.
            shape.tileset_id="mn_live_ice_shack".into();
            shape.metatile_id=variant;
            shape.subtile_column=glyph[0]; shape.subtile_row=glyph[1];
            shape.tile_index=variant*16+u16::from(glyph[1])*4+u16::from(glyph[0]);
        } else if frozen_margin || (seasonal && (phase.frozen() || !native_water) && (!shore || hole)) {
            let night=matches!(source.art_key.time_of_day.as_str(),"nite"|"night");
            shape.tileset_id=(if hole {"mn_live_ice_hole"} else if phase.frozen(){"mn_live_ice"}else{"mn_live_water"}).into();
            frame.palette=if hole || phase.frozen() {if night{[[115,135,174],[89,120,162],[57,97,148],[24,53,86]]}else{[[227,244,250],[170,207,229],[81,156,193],[35,102,153]]}}else if night{[[91,148,183],[63,119,165],[42,88,143],[29,67,114]]}else{[[148,216,244],[95,184,225],[49,145,208],[34,113,178]]};
            let variant=(p.x as i32*11+p.y as i32*7).rem_euclid(5);
            for y in 0..8 {for x in 0..8 {let gx=(position[0]%2*8+x as i32)-8;let gy=(position[1]%2*8+y as i32)-8;let r=gx*gx*3+gy*gy*5;
                frame.indices[y*8+x]=if hole {if r<110{3}else if r<170{2}else if r<230{1}else{0}}
                    else if phase.frozen(){if variant==0&&(gx+gy/2+3).abs()<1{2}else if (gx*13+gy*7+variant).rem_euclid(31)==0{1}else{0}}
                    else {if (gx+gy*3+variant).rem_euclid(17)<2{1}else{2}};
            }}
        } else {
            if matches!(permission, permissions::ICE | permissions::ICE_2B) {return None;}
            // The actual LCD ground palette supplies seasonal land pigments.
            // For level roads use the audited snow street treatment as well;
            // leave native roof/prop silhouettes to their real 3D models.
            let paint=if raw=="WALL" && (classic.staples_barrier.as_ref().is_some_and(|art|art.draw(position,block,glyph,&mut frame)) || classic.shore_stunted_spruce.as_ref().is_some_and(|art|art.draw(position,block,glyph,&mut frame))) {Some(Paint{slot:0,fill:Fill::Tile})}
                else if matches!(raw,"FLOOR"|"FLOOR_00") {classic.place_native(0,glyph,block,position,false,&mut frame)} else {classic.apply(0,glyph,&mut frame)};
            if paint.is_none(){return None;}
        }
        let mut pixels=[255u8;256];
        for (i,&ink) in frame.indices.iter().enumerate(){pixels[i*4..i*4+3].copy_from_slice(&frame.palette[ink as usize]);}
        Some(pixels)
    }

    /// Allocate each distinct drawing in the same cache used by live terrain.
    pub(super) fn swatch(
        &mut self,
        pixels: [u8; 256],
        images: &mut bevy::prelude::Assets<bevy::prelude::Image>,
    ) -> bevy::prelude::Handle<bevy::prelude::Image> {
        use bevy::asset::RenderAssetUsages;
        use bevy::image::{Image, ImageSampler};
        use bevy::render::render_resource::{Extent3d, TextureDimension, TextureFormat};
        // Cached 8x8 swatches are shared across geometry and preloads. Bound
        // allocations even in a long session across all four seasons.
        if let Some(texture) = self.tiles.get(&pixels) {
            return texture.clone();
        }
        // Keep handles for overlapping preloads across a cache rotation.
        // A full clear gives identical pixels new IDs and rejects the mesh.
        let previous = self.previous_tiles.remove(&pixels);
        if self.tiles.len() >= 4096 {
            self.previous_tiles = std::mem::take(&mut self.tiles);
        }
        self.tiles.entry(pixels).or_insert_with(||{
            if let Some(texture) = previous {
                return texture;
            }
            let mut image=Image::new(Extent3d{width:8,height:8,depth_or_array_layers:1},TextureDimension::D2,pixels.to_vec(),TextureFormat::Rgba8UnormSrgb,RenderAssetUsages::default());
            image.sampler=ImageSampler::nearest();images.add(image)
        }).clone()
    }
}

#[cfg(test)]
mod tests {
    use std::path::PathBuf;

    use bevy::asset::Assets;
    use bevy::image::Image;
    use crystal_assets::{AssetRoot, read_loaded_verified_compiled_game_pack};
    use crystal_runtime::CrystalRuntime;

    use super::super::load_tileset_art;
    use super::{
        BattleTransitionTile, CLASSIC_SCROLL_TILES_X, Fill, GREEN, NIGHT_GREEN, PINE, Paint,
        Pattern, WATER, blit, field_palette, outdoor_sheet, outdoors, palette, pattern,
        winter_palette,
    };

    #[test]
    fn trees_and_cliff_feet_reveal_the_same_meadow_in_both_directions() {
        let width = CLASSIC_SCROLL_TILES_X as usize;
        for (time, palette) in [("day", GREEN), ("morn", GREEN), ("nite", NIGHT_GREEN)] {
            let mut tiles = vec![
                BattleTransitionTile {
                    indices: [1; 64],
                    palette,
                    priority_from_row: None,
                };
                8
            ];
            // The packed lawn has 37, 24 and 3 pixels of its first three inks.
            tiles[5].indices[0..3].fill(2);
            tiles[5].indices[27..].fill(0);
            tiles[1].indices[0..5].fill(2);
            tiles[2].indices[3..8].fill(2);
            tiles[4].indices.fill(0);
            tiles[4].indices[10..20].fill(3);
            tiles[4].priority_from_row = Some(4);
            let mut layout = [5; 16];
            layout[12..].copy_from_slice(&[1, 0, 0, 2]);
            let sheet = outdoor_sheet("johto", time, &tiles, &layout);
            let mut frames = tiles.clone();
            let mut paints = Vec::new();
            for id in [0, 1, 2, 4, 5, 6] {
                paints.push(
                    sheet
                        .apply(id, id as u8, &mut frames[id])
                        .expect("field ink"),
                );
                assert_eq!(frames[id].indices, tiles[id].indices);
                assert_eq!(frames[id].priority_from_row, tiles[id].priority_from_row);
            }
            let mut data = vec![255; width * 64 * 4];
            blit(&paints, &frames, &mut data);
            let pixel = |id, p| {
                let start = ((p / 8 * width + id) * 8 + p % 8) * 4;
                &data[start..start + 3]
            };
            for p in 0..64 {
                for id in [0, 1, 2, 4] {
                    let ink = frames[id].indices[p];
                    if ink == u8::from(id != 4) {
                        assert_eq!(pixel(id, p), pixel(5, p), "{id} at {p}, {time}");
                    } else {
                        assert_eq!(pixel(id, p), frames[id].palette[usize::from(ink)]);
                    }
                }
                assert_eq!(pixel(6, p), frames[6].palette[1], "unrelated solid fill");
            }
        }
    }

    #[test]
    fn night_flowers_use_current_frame_ink_over_the_meadow() {
        let mut tiles = vec![
            BattleTransitionTile {
                indices: [0; 64],
                palette: NIGHT_GREEN,
                priority_from_row: None,
            };
            6
        ];
        tiles[5].indices[..24].fill(1);
        tiles[5].indices[24..27].fill(2);
        tiles[3].palette = [[12; 3], [80; 3], [150; 3], [200; 3]];
        let bed = [5, 5, 5, 5, 5, 3, 5, 3, 3, 5, 3, 5, 5, 5, 5, 5];
        let sheet = outdoor_sheet("johto", "nite", &tiles, &bed);
        let mut flower = tiles[3].clone();
        flower.indices[1] = 2;
        let paint = sheet.apply(0, 3, &mut flower).expect("flower bed");
        let mut data = vec![255; CLASSIC_SCROLL_TILES_X as usize * 64 * 4];
        blit(&[paint], &[flower], &mut data);
        assert_eq!(data[..3], sheet.tiles[5].palette[1]);
        assert_eq!(data[4..7], tiles[3].palette[2]);
        let other = outdoor_sheet("johto", "nite", &tiles, &[3; 16]);
        assert!(other.apply(0, 3, &mut tiles[3].clone()).is_none());
    }

    #[test]
    fn colour_binding_preserves_the_current_wave_and_priority_mask() {
        let tile = BattleTransitionTile {
            indices: [2; 64],
            palette: WATER,
            priority_from_row: Some(4),
        };
        let atlas = [tile.clone()];
        let mut animated = tile;
        animated.indices = std::array::from_fn(|i| (i % 4) as u8);
        let wave = animated.indices;
        let sheet = outdoor_sheet("johto", "day", &atlas, &[]);
        assert!(sheet.apply(0, 0, &mut animated).is_some());
        assert_ne!(animated.palette, WATER);
        assert_eq!(animated.indices, wave);
        assert_eq!(animated.priority_from_row, Some(4));
        let palette = animated.palette;
        let dark = outdoor_sheet("johto", "dark", &atlas, &[]);
        assert!(dark.apply(0, 0, &mut animated).is_none());
        assert_eq!(animated.palette, palette);
    }

    #[test]
    fn mothlight_lake_uses_repacked_wave_not_the_legacy_blank_or_lodge_glyphs() {
        let mut layout = vec![0; 0x36 * 16];
        assert_eq!(super::super::mothlight_water_glyph(&layout), None);
        layout[0x35 * 16..].fill(157);
        assert_eq!(super::super::mothlight_water_glyph(&layout), Some(157));
        layout[0x35 * 16 + 1] = 12;
        assert_eq!(super::super::mothlight_water_glyph(&layout), None);
    }

    #[test]
    fn reused_ground_slots_keep_their_own_design() {
        let mut drawing = BattleTransitionTile {
            indices: [0; 64],
            palette: GREEN,
            priority_from_row: None,
        };
        drawing.indices[37..61].fill(1);
        drawing.indices[61..].fill(2);
        assert_eq!(pattern("johto", &[], 5, &drawing), Pattern::Meadow);
        drawing.indices[0] = 3;
        assert_eq!(
            pattern("mn_mothlight_exterior", &[], 5, &drawing),
            Pattern::Other
        );
    }

    #[test]
    fn pine_outlines_follow_the_clock() {
        let original = [super::DAY, PINE[0], PINE[1], PINE[2]];
        let day = field_palette(Pattern::Other, original, "day").expect("lit pine");
        let night = field_palette(Pattern::Other, original, "nite").expect("moonlit pine");
        for i in 1..=3 {
            assert!(day[i][1] > night[i][1]);
        }
    }

    #[test]
    fn quiet_ground_meets_the_blades_without_masking_their_shape() {
        let low = palette(Pattern::Meadow, GREEN, false).expect("ground");
        let tall = palette(Pattern::Other, GREEN, false).expect("encounters");
        assert_eq!(low[0], tall[0]);
        assert!(low[0][1] - low[1][1] < 20);
        assert!(low[1][1] - tall[2][1] > 60);
        assert_ne!(palette(Pattern::Other, GREEN, true), Some(tall));
        let tile = BattleTransitionTile {
            indices: std::array::from_fn(|i| (i % 4) as u8),
            palette: tall,
            priority_from_row: Some(0),
        };
        let mut data = vec![255; CLASSIC_SCROLL_TILES_X as usize * 64 * 4];
        data[32..36].fill(0);
        blit(
            &[Paint {
                slot: 1,
                fill: Fill::Tile,
            }],
            &[tile.clone(), tile],
            &mut data,
        );
        assert_eq!(&data[28..36], &[255, 255, 255, 255, 0, 0, 0, 0]);
        assert_eq!(&data[36..39], &tall[1]);
        assert_eq!(data[39], 255);
    }

    #[test]
    fn native_foliage_with_neutral_background_follows_the_same_season() {
        use super::{DAY, DAWN, Ground, landscape::Light, seasons};
        let aliases = [GREEN, [DAY, GREEN[1], GREEN[2], GREEN[3]],
            [DAWN, GREEN[1], GREEN[2], GREEN[3]]];
        let tiles = aliases.map(|palette| BattleTransitionTile {
            palette, indices: [2; 64], priority_from_row: None,
        });
        let mut sheet = outdoor_sheet("johto", "day", &tiles, &[]);
        for alias in aliases {
            assert_eq!(palette(Pattern::Forest, alias, false), palette(Pattern::Forest, GREEN, false));
        }
        sheet.snow = true;
        seasons::apply(&mut sheet, &tiles, "johto", Ground::Snow, Light::Day);
        assert_eq!(sheet.tiles[0].palette, sheet.tiles[1].palette);
        assert_eq!(sheet.tiles[0].palette, sheet.tiles[2].palette);
        assert_ne!(sheet.tiles[1].palette, tiles[1].palette);
        assert_eq!(sheet.tiles[1].indices, tiles[1].indices);
    }
    #[test]
    fn shared_sheets_retain_other_regions_indoor_and_private_art() {
        assert!(outdoors("MnR01C00R00", Some("ROUTE")));
        assert!(outdoors("MnWinona", Some("TOWN")));
        assert!(!outdoors("NewBarkTown", Some("TOWN")));
        assert!(!outdoors("MnWinonaHome1F", Some("INDOOR")));
        assert_ne!(
            winter_palette(Pattern::Meadow, GREEN),
            palette(Pattern::Meadow, GREEN, false)
        );
        let mut private = GREEN;
        private[1] = [152, 205, 89];
        assert!(palette(Pattern::Meadow, private, false).is_none());
        assert!(palette(Pattern::Meadow, [[0; 3]; 4], false).is_none());
    }

    #[test]
    #[ignore = "requires CRYSTAL_RENDER_TEST_PACK containing MnR01C00R00"]
    fn route_one_daylight_matches_the_grass_below_the_barn() -> anyhow::Result<()> {
        let path = PathBuf::from(std::env::var_os("CRYSTAL_RENDER_TEST_PACK").expect("pack path"));
        let assets = AssetRoot::new(path.parent().expect("pack directory"));
        let runtime = CrystalRuntime::from_loaded_compiled_pack(
            &assets,
            read_loaded_verified_compiled_game_pack(&path)?,
        )?;
        let root = runtime.materialize_runtime_files()?;
        let map = &runtime.data().maps["MnR01C00R00"];
        let bank = &map.attributes.tileset_name;
        let definition = &runtime.data().tilesets[bank];
        assert!(outdoors(
            "MnR01C00R00",
            map.attributes.environment.as_deref()
        ));
        // Walking square (40, 22) is the northwest corner of its metatile.
        let block = map.blocks[11 * usize::from(map.attributes.width) + 20];
        let start = 16 * usize::from(block);
        let mut images = Assets::<Image>::default();
        for time in ["day", "morn", "nite", "dark"] {
            let art = load_tileset_art(&root, bank, time, &definition.palette_map, &mut images)?;
            let classic = outdoor_sheet(bank, time, &art.transition_tiles, &art.metatile_layout);
            for (i, tile) in art.transition_tiles.iter().enumerate() {
                let mut rendered = tile.clone();
                classic.apply(i, u8::try_from(i)?, &mut rendered);
                assert_eq!(rendered.indices, tile.indices, "{time} tile {i:#04x}");
                assert_eq!(rendered.priority_from_row, tile.priority_from_row);
                assert_eq!(classic.tiles[i].indices, tile.indices);
            }
            let grass = [0, 1, 4, 5].map(|offset| usize::from(art.metatile_layout[start + offset]));
            assert_eq!(grass, [5, 4, 4, 4]);
            let ink = |i: usize| {
                let tile = &art.transition_tiles[i];
                palette(pattern(bank, &[], i, tile), tile.palette, time == "morn")
            };
            for glyph in grass {
                assert_eq!(
                    ink(glyph).is_some(),
                    matches!(time, "day" | "morn"),
                    "{time}"
                );
            }
            assert!(
                ink(0x14).is_none(),
                "water should use its own frame palette"
            );
        }
        Ok(())
    }
}
