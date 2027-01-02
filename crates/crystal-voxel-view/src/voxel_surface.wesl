@if(VOXEL_DISTANT && !PREPASS_PIPELINE)
import bevy_pbr::render::pbr_bindings::{base_color_texture, base_color_sampler};
@if(PREPASS_PIPELINE)
import bevy_pbr::prepass::io::{VertexOutput, FragmentOutput};
@else
import bevy_pbr::render::forward_io::{VertexOutput, FragmentOutput};
@if(PREPASS_PIPELINE && MOTION_VECTOR_PREPASS)
import bevy_pbr::render::pbr_prepass_functions::calculate_motion_vector;
import bevy_pbr::render::{
    pbr_fragment::pbr_input_from_standard_material,
    pbr_types::STANDARD_MATERIAL_FLAGS_BASE_COLOR_TEXTURE_BIT,
    pbr_functions::{alpha_discard, main_pass_post_lighting_processing},
    mesh_view_bindings,
    mesh_view_types::DIRECTIONAL_LIGHT_FLAGS_SHADOWS_ENABLED_BIT,
    shadows::fetch_directional_shadow,
    pbr_lighting::ltc_integrate_quad,
};
@if(VOXEL_MATERIAL_LIGHTING && VOXEL_HDR && !PREPASS_PIPELINE && !NO_ARRAY_TEXTURES_SUPPORT && !WEBGL2)
import bevy_pbr::render::{
    shadows::{get_cascade_index, world_to_directional_light_local},
    shadow_sampling::sample_shadow_map_hardware,
};
@if(VOXEL_MATERIAL_LIGHTING && VOXEL_HDR && DEPTH_PREPASS && NORMAL_PREPASS && !MULTISAMPLED && !PREPASS_PIPELINE)
import bevy_pbr::{
    prepass::utils::{prepass_depth, prepass_normal},
    render::view_transformations::{frag_coord_to_ndc, position_ndc_to_world},
};
@if(VOXEL_MATERIAL_LIGHTING && ENVIRONMENT_MAP)
import bevy_pbr::light_probe::environment_map::compute_radiances;
@if(VOXEL_MATERIAL_LIGHTING)
import bevy_pbr::render::{pbr_lighting::LayerLightingInput, clustered_forward::ClusterableObjectIndexRanges};
@if(VOXEL_STAGE_LIGHT && !PREPASS_PIPELINE)
import bevy_pbr::render::clustered_forward as clustering;
@if((VOXEL_FIELD_PERSON || VOXEL_STAGE_LIGHT) && !PREPASS_PIPELINE)
import bevy_pbr::render::{
    pbr_functions::apply_pbr_lighting,
    pbr_types::{PbrInput, STANDARD_MATERIAL_FLAGS_METALLIC_ROUGHNESS_TEXTURE_BIT,
        STANDARD_MATERIAL_FLAGS_UNLIT_BIT},
};

// Masks stay at exact LOD zero. Painted 3D detail uses gradients computed
// before any material branch/discard, keeping WGSL derivatives well-defined.
fn sample_detail(tex: texture_2d<f32>, tex_sampler: sampler,
    uv: vec2<f32>, dx: vec2<f32>, dy: vec2<f32>) -> vec4<f32> {
@if(VOXEL_MATERIAL_LIGHTING)
    return textureSampleGrad(tex, tex_sampler, uv, dx, dy);
@else
    return textureSampleLevel(tex, tex_sampler, uv, 0.0);
}

// A cached material controls the whole authored wall/roof group. The ordinary
// shadow prepass never reads this forward-only fade, so lighting stays stable.
struct CutawayUniform {
    bottom_radius: vec4<f32>,
    top_feather: vec4<f32>,
    fade: vec4<f32>,
}
struct VoxelSurfaceUniform {
    cutaway: CutawayUniform,
    water_enabled: vec4<f32>,
    cave_reveal: vec4<f32>,
    water_deep: vec4<f32>,
    water_foam: vec4<f32>,
    water_bounds: vec4<f32>,
    water_style: vec4<f32>,
    water_phase: vec4<f32>,
    water_motion: vec4<f32>,
    water_contact: vec4<f32>,
    water_chart: vec4<f32>,
    cave_exits: array<vec4<f32>, 4>,
    cave_sky: vec4<f32>,
    city_night: vec4<f32>,
    city_windows: array<vec4<f32>, 32>,
    city_window_planes: array<vec4<f32>, 32>,
    battle_clearance: array<vec4<f32>, 2>,
    battle_clearance_shape: array<vec4<f32>, 2>,
    battle_grass_contact: array<vec4<f32>, 2>,
    battle_contact_shape: array<vec4<f32>, 2>,
    battle_grass_mask_info: vec4<f32>,
    sun_plane: vec4<f32>,
    guide_survey: vec4<f32>,
    ground_contacts: array<vec4<f32>, 8>,
    clock_hands: vec4<f32>,
    beacon: vec4<f32>,
    currents: array<vec4<f32>, 16>,
}
@group(constants::MATERIAL_BIND_GROUP) @binding(100) var<uniform> terrain: VoxelSurfaceUniform;
@group(constants::MATERIAL_BIND_GROUP) @binding(101) var water_mask: texture_2d<f32>;
@group(constants::MATERIAL_BIND_GROUP) @binding(102) var water_mask_sampler: sampler;
@group(constants::MATERIAL_BIND_GROUP) @binding(103) var water_shore: texture_2d<f32>;
@group(constants::MATERIAL_BIND_GROUP) @binding(104) var water_shore_sampler: sampler;
@group(constants::MATERIAL_BIND_GROUP) @binding(105) var painted_stone: texture_2d<f32>;
@group(constants::MATERIAL_BIND_GROUP) @binding(106) var painted_stone_sampler: sampler;
@group(constants::MATERIAL_BIND_GROUP) @binding(107) var painted_bedrock: texture_2d<f32>;
@group(constants::MATERIAL_BIND_GROUP) @binding(108) var painted_bedrock_sampler: sampler;
@group(constants::MATERIAL_BIND_GROUP) @binding(109) var battle_grass_mask: texture_2d<f32>;
@group(constants::MATERIAL_BIND_GROUP) @binding(110) var battle_grass_mask_sampler: sampler;

fn water_impact(uv: vec2<f32>) -> f32 {
    let size = vec2<i32>(textureDimensions(water_mask));
    let p = uv * vec2<f32>(size) - vec2<f32>(0.5);
    let cell = vec2<i32>(floor(p));
    let f = fract(p);
    let hi = size - vec2<i32>(1);
    let a = textureLoad(water_mask, clamp(cell, vec2<i32>(0), hi), 0).a;
    let b = textureLoad(water_mask, clamp(cell + vec2<i32>(1,0), vec2<i32>(0), hi), 0).a;
    let c = textureLoad(water_mask, clamp(cell + vec2<i32>(0,1), vec2<i32>(0), hi), 0).a;
    let d = textureLoad(water_mask, clamp(cell + vec2<i32>(1,1), vec2<i32>(0), hi), 0).a;
    return 1.0 - mix(mix(a,b,f.x), mix(c,d,f.x), f.y);
}

// Forward-only aperture; floors, fragments behind the body and shadow
// geometry remain intact. The capsule follows source-backed body support.
fn player_reveal_strength(world: vec4<f32>, aperture_only: bool, radius_scale: f32,
    grounded: bool, protect_footing: bool) -> f32 {
    if terrain.cutaway.bottom_radius.w <= 0.0 { return 0.0; }
    // A faded inner wall must fade down to its base. Keeping its bottom at a
    // player-relative height left opaque stumps that looked like false steps.
    // Authored low surfaces and the outer rock enclosure keep their relief.
    if terrain.cave_reveal.w > 0.5
        && world.y <= terrain.cutaway.bottom_radius.y + terrain.cutaway.bottom_radius.w * 0.40 { return 0.0; }
    let bottom = mesh_view_bindings::view.view_from_world * vec4<f32>(terrain.cutaway.bottom_radius.xyz, 1.0);
    let top = mesh_view_bindings::view.view_from_world * vec4<f32>(terrain.cutaway.top_feather.xyz, 1.0);
    let fragment = mesh_view_bindings::view.view_from_world * world;
    let bottom_clip = mesh_view_bindings::view.clip_from_world * vec4<f32>(terrain.cutaway.bottom_radius.xyz, 1.0);
    let top_clip = mesh_view_bindings::view.clip_from_world * vec4<f32>(terrain.cutaway.top_feather.xyz, 1.0);
    let fragment_clip = mesh_view_bindings::view.clip_from_world * world;
    if min(min(bottom_clip.w, top_clip.w), fragment_clip.w) <= 0.0 { return 0.0; }
    // Project into foot-plane units to preserve aspect ratio under either
    // orthographic or perspective cameras, including user-controlled orbit.
    let scale = vec2<f32>(mesh_view_bindings::view.clip_from_view[0][0], mesh_view_bindings::view.clip_from_view[1][1]);
    let b = bottom_clip.xy / scale;
    let t = top_clip.xy / top_clip.w * bottom_clip.w / scale;
    let p = fragment_clip.xy / fragment_clip.w * bottom_clip.w / scale;
    let axis = t - b;
    let along = clamp(dot(p - b, axis) / max(dot(axis, axis), 0.0001), 0.0, 1.0);
    let body_along = (along / top_clip.w)
        / ((1.0 - along) / bottom_clip.w + along / top_clip.w);
    // Tall foreground rock needs to expose the player's floor as well as
    // their body. A body-width pinhole makes feet appear planted in the roof.
    // Keep a clear body-sized center, then dissolve foreground rock over a
    // broad shoulder. Screen-door coverage preserves opaque depth ordering
    // and the unchanged shadow mesh while reading as gradual transparency.
    // Minnesota's enclosing rock also runs between adjacent paths. Open
    // more of the lane beside the trainer, with a short feather at its sides.
    // Measure in projected coordinates so orbiting never opens a rear wall.
    let passage = terrain.cave_reveal.w > 1.5;
    let radius = terrain.cutaway.bottom_radius.w * radius_scale * select(1.0, 1.4, passage);
    let feather = max(terrain.cutaway.top_feather.w, radius * select(0.70, 0.36, passage));
    let offset = p - mix(b, t, along);
    let distance = length(offset * vec2<f32>(select(1.0, 0.64, passage), 1.0));
    let shoulder = 1.0 - smoothstep(radius - feather, radius, distance);
    let depth = fragment.z - mix(bottom.z, top.z, body_along);
    // Fade the full foreground wall, not only a hole around the trainer.
    // Compare on the foot plane: height must not turn a distant rear wall
    // into a foreground blocker under the pitched camera. Both stone and
    // ice use this same rule, and it follows the user's camera orbit.
    let foot_plane = mesh_view_bindings::view.view_from_world
        * vec4<f32>(world.x, terrain.cutaway.bottom_radius.y, world.z, 1.0);
    let front_depth = foot_plane.z - bottom.z;
    // Height alone can bring a distant rear wall into the body's projected
    // depth range. Its base must also be in front before opening an aperture;
    // otherwise tall enclosing rock develops floating holes behind the room.
    let foreground = select(1.0, smoothstep(-terrain.cutaway.bottom_radius.w * 0.35,
        0.0, front_depth), grounded);
    // Shallow frozen rims can cover the shoes while sitting only a few
    // world units in front. Their depth feather follows the body radius,
    // while the broad screen-space shoulder still dissolves gradually.
    let depth_feather = select(max(radius * 0.35, 0.16),
        max(terrain.cutaway.bottom_radius.w * 0.10, 0.16), aperture_only);
    let aperture = shoulder * smoothstep(0.15, depth_feather, depth) * foreground;
    if protect_footing {
        // On a rolling crest the lower semicircle can cut through the very
        // hill we're standing on. End the opening at the projected soles.
        // A distant wall can still hide the shoes, so keep a narrow margin
        // there and leave the head and shoulder aperture full size.
        let above = dot(p - b, axis) / max(length(axis), 0.0001);
        let rise = terrain.cutaway.bottom_radius.w;
        let margin = mix(0.025, 0.17, smoothstep(rise, 3.0 * rise, front_depth));
        // A stair cheek beside the player is often closer than their feet
        // while still clear of their silhouette. Keep its stone continuous.
        // More distant foreground cliffs retain the wide opening.
        let side = 1.0 - smoothstep(0.52 * rise, 0.92 * rise, abs(offset.x));
        let lane = mix(side, 1.0, smoothstep(1.30 * rise, 3.0 * rise, front_depth));
        return lane * aperture * smoothstep(-rise * margin, rise * 0.13, above);
    }
    // Feather across both sides of the foot plane. A one-sided transition
    // kept grazing side faces opaque immediately beside dissolved rock,
    // leaving thin diagonal slivers through otherwise readable passages.
    // Distant rear rock remains solid; front rock retains its faint outline.
    let wall_fade = 0.88 * smoothstep(-terrain.cutaway.bottom_radius.w * 3.0,
        terrain.cutaway.bottom_radius.w * 1.20, front_depth);
    let strength = max(aperture, select(wall_fade, 0.0, terrain.cave_reveal.w > 0.5 || aperture_only));
    return strength;
}

fn reveal_player(world: vec4<f32>, pixel: vec2<f32>, aperture_only: bool, radius_scale: f32, mineral_dissolve: bool) {
    let strength = player_reveal_strength(world, aperture_only, radius_scale, true, mineral_dissolve);
    // Keep the mineral dissolve screen-stable without the diagonal stripes
    // of interleaved-gradient noise on grazing faces. All rock layers share
    // this pixel sample; no frame seed means the shoulder cannot flicker.
    var coverage = fract(52.9829189 * fract(dot(floor(pixel), vec2<f32>(0.06711056, 0.00583715))));
    if mineral_dissolve {
        let pixel_id = vec2<u32>(floor(pixel));
        var seed = (pixel_id.x * 1597334677u) ^ (pixel_id.y * 3812015801u);
        seed = (seed ^ (seed >> 16u)) * 2246822519u;
        seed = (seed ^ (seed >> 13u)) * 3266489917u;
        seed = seed ^ (seed >> 16u);
        coverage = f32(seed >> 8u) * (1.0 / 16777216.0);
    }
    if strength > coverage { discard; }
}

fn reveal_cave_player(world: vec4<f32>, pixel: vec2<f32>, aperture_only: bool, radius_scale: f32) {
    if terrain.cave_reveal.x < 0.5 || terrain.cutaway.bottom_radius.w <= 0.0 { return; }
    if terrain.cave_reveal.z < -0.5 {
        // A threshold across the whole foot plane shears through pillars
        // beside the path. Open only the rock projected over the trainer.
        // Keep the same stable feather on both sides of a narrow pillar.
        reveal_player(world, pixel, true, min(radius_scale, 2.25), true);
        return;
    }
    reveal_player(world, pixel, aperture_only, radius_scale, false);
}

// The palette and baked face shade are the surface color. The sun pass
// contributes visibility only, without applying another PBR light response.
// Adjacent relief cells must agree exactly at a shared corner. Evaluating
// sin(dot(p,...)) in large, connected maps let different multiply-add
// roundings move the same corner to opposite ends of the color range.
// Keep fractional layer identifiers and mix the signed lattice as integers.
fn mineral_hash(p: vec3<f32>) -> f32 {
    let key = bitcast<vec3<u32>>(vec3<i32>(round(p * 64.0)));
    var h = key.x * 0x8da6b343u + key.y * 0xd8163841u + key.z * 0xcb1ab31fu;
    h = (h ^ (h >> 16u)) * 0x7feb352du;
    h = (h ^ (h >> 15u)) * 0x846ca68bu;
    return f32(h ^ (h >> 16u)) * (1.0 / 4294967296.0);
}

// The solid outdoor material owns a cached lattice in the unused alpha of
// its stone texture. Outside the chart retain the original unbounded field.
fn town_grain(p: vec2<f32>) -> f32 {
    let cell=floor(p);
    let t=fract(p);
    let f=t*t*(vec2<f32>(3.0)-2.0*t);
@if(VOXEL_EXTERIOR) {
    let size = vec2<f32>(textureDimensions(painted_bedrock));
    let grid = cell + floor(size * 0.5);
    if all(grid >= vec2<f32>(0.0)) && all(grid < size - 1.0) {
        return textureSampleLevel(painted_bedrock, painted_bedrock_sampler,
            (grid + f + 0.5) / size, 0.0).a;
    }
}
    return mix(mix(mineral_hash(vec3<f32>(cell,17.0)),
        mineral_hash(vec3<f32>(cell+vec2<f32>(1.0,0.0),17.0)),f.x),
        mix(mineral_hash(vec3<f32>(cell+vec2<f32>(0.0,1.0),17.0)),
        mineral_hash(vec3<f32>(cell+vec2<f32>(1.0),17.0)),f.x),f.y);
}

// Existing rooted crown UV marks native vegetation, including woody
// branches and painted snow. The local pigment is authored before lighting:
// exposed needles have green dominance, autumn foliage is bright chromatic,
// and actual accumulated snow is pale/cool on upward-facing branch surfaces.
// Use continuous weights so a partially snow-laden spray stays one material.
fn crown_material_weights(pigment:vec3<f32>,normal:vec3<f32>) -> vec2<f32> {
    let verdant=smoothstep(0.008,0.055,pigment.g-pigment.r)
        *smoothstep(0.035,0.10,pigment.g);
    let autumn=smoothstep(0.26,0.48,pigment.r)*smoothstep(0.07,0.19,pigment.g)
        *(1.0-smoothstep(0.12,0.27,pigment.b));
    let snow=smoothstep(0.24,0.58,pigment.r)*smoothstep(0.32,0.67,pigment.b)
        *smoothstep(-0.04,0.10,pigment.b-pigment.r)
        *smoothstep(0.18,0.65,normal.y);
    return vec2<f32>(clamp(max(verdant,autumn)*(1.0-snow),0.0,1.0),snow);
}

// Project the same sky through tree tops, eaves, stairs and water onto the
// ground. The three different wave directions travel smoothly through the
// engine's hourly elapsed-time wrap. Reduced motion holds the sky still.
fn sun_breaks(world: vec3<f32>, sun: vec3<f32>) -> f32 {
    let plane = terrain.sun_plane;
    let map = plane.xy + (world.xz - world.y * sun.xz / max(sun.y, 0.32)) * plane.z;
    let time = mesh_view_bindings::globals.time * plane.w;
    let billow = sin(dot(map, vec2<f32>(0.29, -0.23)) - time * 0.523598776);
    let drift = sin(dot(map, vec2<f32>(0.16, 0.38)) - time * 0.41887902 + billow * 1.25);
    let fringe = sin(dot(map, vec2<f32>(0.61, 0.14)) - time * 1.04719755 + drift);
    return smoothstep(-0.65, 0.45, billow + drift * 0.76 + fringe * 0.32 + 0.27);
}

// One dominant light/shade break, a narrow top light and a quieter return
// in the shadow. Filter changes in the normal, never the painted albedo.
fn cel_key(cosine: f32, footprint: f32) -> f32 {
    let width = 0.017 + min(0.20, 0.52 * footprint);
    let bounce = smoothstep(-0.09 - width, -0.09 + width, cosine);
    let lit = smoothstep(0.39 - width, 0.39 + width, cosine);
    let top = smoothstep(0.84 - width, 0.84 + width, cosine);
    let steps = 0.16 * bounce + 0.63 * lit + 0.21 * top;
    return mix(steps, clamp(0.18 + cosine * 0.82, 0.0, 1.0), 0.065);
}

// Lamps, moonlight and painted palettes already define their own value.
// Bend that light toward the same bands without introducing a second sun.
fn cel_fill(facing: f32, footprint: f32) -> vec3<f32> {
    let diffuse = clamp(0.18 + 0.82 * facing, 0.0, 1.0);
    let key = cel_key(facing, footprint);
    let cool = mix(vec3<f32>(0.94, 0.95, 1.0), vec3<f32>(1.0), key);
    return cool * ((0.66 + 0.34 * key) / (0.66 + 0.34 * diffuse));
}

// Carry the regional models' lower shadow pigment and crown highlight
// onto arbitrary world colors. Work on the lit pigment, before atmospheric
// perspective, so neither haze nor the underlying artwork is posterized.
fn cel_paint(rgb: vec3<f32>, n: vec3<f32>, light: vec3<f32>, width: f32,
    matte: f32) -> vec3<f32> {
    let band = cel_key(dot(n, light), width);
    let peak = max(rgb.r, max(rgb.g, rgb.b));
    let body = smoothstep(0.003, 0.06, peak) * (1.0 - smoothstep(0.52, 1.15, peak));
    let shade = vec3<f32>(0.90, 0.96, 1.10);
    let sun = vec3<f32>(1.24, 1.18, 1.10);
    // A sunlit horizontal plane already receives the full sky. Keep the
    // strongest fill on vertical faces, especially in cast shadow.
    let plane = smoothstep(0.72, 0.99, n.y);
    let light_color = mix(shade, sun, band);
    let lower = 1.0 - smoothstep(-0.25, 0.03, n.y);
    let lift = 0.38 * (1.0 - smoothstep(0.04, 0.46, peak)) * (1.0 - 0.82 * plane);
    let ink = min(rgb.r, min(rgb.g, rgb.b));
    let pigment = rgb + (rgb - vec3<f32>(ink)) * (0.18 * body);
    let tint = pigment * light_color * (1.0 + lift * body - 0.20 * lower - 0.12 * plane);
    // Match the tilted glaze on the crest of cheeks, leaves and shells.
    let up = dot(n, vec3<f32>(-0.28, 0.94, 0.19));
    let crest = 1.0 - smoothstep(0.025, 0.09 + min(width, 0.12), abs(up - 0.89));
    let wash = vec3<f32>(0.085, 0.10, 0.12) * (peak * body * crest);
    return mix(rgb, tint + wash, 0.42 + 0.58 * matte);
}

// Outline the near side of a depth break only. Reverse-Z is affine on
// each triangle. Extrapolate it one pixel so steep roofs and pavements
// don't develop stripes. Scale the threshold by the active projection.
@if(VOXEL_MATERIAL_LIGHTING && VOXEL_HDR && DEPTH_PREPASS && NORMAL_PREPASS && !MULTISAMPLED && !PREPASS_PIPELINE)
fn contour(frag: vec4<f32>, slope: vec2<f32>) -> f32 {
    let viewport = mesh_view_bindings::view.viewport;
    let p = mesh_view_bindings::view.clip_from_view;
    let unit = 2.0 * abs(p[2][2] - frag.z * p[2][3]) / (viewport.w * abs(p[1][1]));
    let offsets = array<vec2<f32>, 4>(vec2<f32>(1., 0.), vec2<f32>(-1., 0.),
        vec2<f32>(0., 1.), vec2<f32>(0., -1.));
    var edge = 0.0;
    var coverage = 0.0;
    for (var i = 0u; i < 4u; i += 1u) {
        let xy = frag.xy + offsets[i];
        if any(xy < viewport.xy) || any(xy >= viewport.xy + viewport.zw) { continue; }
        let z = prepass_depth(vec4<f32>(xy, 0., 1.), 0u);
        let dz = min(dot(offsets[i], slope), unit);
        let gap = frag.z - z + dz;
        if gap <= 1.35 * unit { continue; }
        // A single uncovered sample between coplanar tiles is a crack,
        // not a silhouette. Confirm that the background continues past it.
        let beyond = xy + offsets[i];
        if any(beyond < viewport.xy) || any(beyond >= viewport.xy + viewport.zw) { continue; }
        let far_z = prepass_depth(vec4<f32>(beyond, 0., 1.), 0u);
        let depth_break = min(gap, frag.z - far_z + 2.0 * dz);
        let stroke = smoothstep(1.35 * unit, 4.5 * unit, depth_break);
        edge = max(edge, stroke);
        coverage += stroke;
    }
    // Several exposed sides usually mean a subpixel twig, spoke or tuft.
    // Leave some of its paint visible instead of turning it into black dots.
    return edge * (1.0 - 0.68 * smoothstep(1.0, 3.1, coverage));
}

fn cel_visibility(visibility: f32) -> f32 {
    return mix(visibility, smoothstep(0.19, 0.81, visibility), 0.57);
}

// Use the angular size of one ground cell to separate distant tree lines
// and hills. Local play stays in the first, untouched range. The response
// follows the actual lens, so a tight portrait keeps its original contrast.
fn outdoor_distance(rgb: vec3<f32>, position: vec4<f32>, sun: f32, open_water: bool) -> vec3<f32> {
    if terrain.sun_plane.z <= 0.0 || terrain.guide_survey.x > 0.5 {
        return rgb;
    }
    let view = mesh_view_bindings::view.view_from_world;
    let projection = mesh_view_bindings::view.clip_from_view;
    let depth_tiles = max(0.0, -(view * position).z * terrain.sun_plane.z);
    let range = depth_tiles / max(1.0, projection[1][1]);
    let tilt = abs(view[1].z);
    let shallow = 1.0 - smoothstep(0.56, 0.97, tilt);
    let distant = smoothstep(21.0, 73.0, range);
    // Lens framing controls near contrast. The atmosphere beyond the
    // last line of trees still builds with physical depth on a long lens.
    let beyond = smoothstep(69.0, 146.0, depth_tiles) * smoothstep(20.0, 53.0, range);
    // Hold local blacks and saturation all the way across the street.
    // Only blend into the sky at the far horizon, beyond the playable view.
    let distance = mix(0.16 * distant, 0.90, beyond) * shallow;
    let daylight = smoothstep(0.19, 0.95, sun);
    let amber = smoothstep(0.12, 0.46, sun) * (1.0 - smoothstep(0.52, 0.95, sun));
    let sky = mix(vec3<f32>(0.020, 0.037, 0.081), vec3<f32>(0.337, 0.499, 0.648), daylight)
        + amber * vec3<f32>(0.152, 0.068, 0.018);
    let luminance = dot(rgb, vec3<f32>(0.22, 0.69, 0.09));
    let receding = mix(rgb, vec3<f32>(luminance), 0.40 * distance);
    let vapor = sky * mix(vec3<f32>(1.0), vec3<f32>(0.68, 0.84, 0.82), beyond * daylight);
    // The lower horizon over land is a dark line of trees. Matching it
    // to reflected sky would bleach an entire island before it recedes
    // behind the ridge. Leave snow and sunlit stone a higher value.
    let woods = mix(vec3<f32>(0.006, 0.014, 0.032), vec3<f32>(0.061, 0.139, 0.173), daylight)
        + amber * vec3<f32>(0.012, 0.008, 0.006);
    let pale = smoothstep(0.052, 0.62, luminance);
    let inland = select((0.51 * distant + 0.49 * beyond) * (0.92 - 0.61 * pale), 0.0, open_water);
    return mix(receding, mix(vapor, woods, inland), distance);
}

// Matte diffuse response shared by painted scenery and field figures.
// Skylight is cool, upward bounce is warm, and real cast shadows still
// interrupt the sun. Keep a little reflected color in the deepest folds.
fn clay_diffuse(paint: vec3<f32>, normal: vec3<f32>, view: vec3<f32>,
    sun: vec3<f32>, sky: vec3<f32>, key: vec3<f32>, occlusion: vec3<f32>,
    exposure: f32, footprint: f32) -> vec3<f32> {
    let up = clamp(normal.y * 0.5 + 0.5, 0.0, 1.0);
    let facing = dot(normal, sun);
    let bands = cel_key(facing, footprint);
    let hemisphere = mix(vec3<f32>(0.37, 0.245, 0.202), vec3<f32>(0.32, 0.46, 0.68), up);
    // Side light has a warm terminator. The lit face loses some blue
    // skylight as the sun takes over, with a softer return from below.
    let shoulder = smoothstep(-0.36, 0.04, facing) * (1.0 - smoothstep(0.04, 0.49, facing));
    let warmth = vec3<f32>(0.112, 0.044, 0.015) * shoulder;
    let return_light = hemisphere * sky * occlusion * (1.0 - 0.19 * bands * exposure);
    let direct = key * (vec3<f32>(1.03, 0.91, 0.70) * bands + warmth) * exposure;
    let grazed = 1.0 - clamp(abs(dot(normal, view)), 0.0, 1.0);
    let rim = smoothstep(0.56, 0.87, grazed) * smoothstep(0.12, 0.86, up) * (0.34 + 0.66 * bands);
    // Like the studio sculptures, keep dark pigment dark and let the
    // shadowed folds retain slightly more blue than red or green.
    let pigment = smoothstep(0.012, 0.105, max(paint.r, max(paint.g, paint.b)));
    let scatter = mix(vec3<f32>(0.006, 0.010, 0.021), vec3<f32>(0.015, 0.010, 0.005), bands);
    return paint * (return_light + direct)
        + sky * occlusion * pigment * (scatter + rim * vec3<f32>(0.068, 0.078, 0.089));
}

// In a room the broad source is the ceiling. Keep less of the outdoor
// contrast and let wood and plaster return warm light from below.
fn room_diffuse(normal: vec3<f32>, direction: vec3<f32>, sky: vec3<f32>, key: vec3<f32>,
    occlusion: vec3<f32>, exposure: f32, footprint: f32) -> vec3<f32> {
    let up = clamp(0.5 + normal.y * 0.5, 0.0, 1.0);
    let facing = dot(normal, direction);
    let wrap = clamp((facing + 0.48) / 1.48, 0.0, 1.0);
    let soft = mix(wrap, cel_key(facing + 0.11, footprint + 0.035), 0.80);
    let bounce = mix(vec3<f32>(1.10, 0.94, 0.83), vec3<f32>(0.96, 1.0, 1.07), up);
    let ceiling = mix(0.43, 0.68, up);
    return sky * bounce * occlusion * ceiling + key * cel_visibility(exposure) * (0.082 + 0.32 * soft);
}

fn cloud_light(gap: f32) -> vec3<f32> {
    return mix(vec3<f32>(0.79, 0.86, 0.99), vec3<f32>(1.06, 1.03, 0.96), gap);
}

// Painted faces already encode diffuse shading. In open daylight the
// sun-facing part of that paint is lit by the key, even when a nearby
// wall hides part of the sky. Charge the contact term only to the fill.
fn painted_light(sky: vec3<f32>, exposed: vec3<f32>, visibility: f32,
    occlusion: vec3<f32>, facing: f32, exterior_day: f32) -> vec3<f32> {
    let shade = sky * occlusion;
    var light = mix(shade, exposed, visibility);
@if(VOXEL_MATERIAL_LIGHTING) {
    light *= mix(vec3<f32>(1.0), occlusion, 0.28 * visibility);
@if(VOXEL_HDR) {
    let exposed_fill = mix(occlusion, vec3<f32>(1.0), 0.60 * facing);
    light = mix(light, mix(shade, exposed * exposed_fill, visibility), exterior_day);
}
}
    return light;
}

// Local occlusion stays on the supporting surface. The height gate excludes
// tabletops, stairs on other levels and walls behind the trainer.
fn ground_occlusion(world: vec3<f32>) -> f32 {
    var shade = 0.0;
    for (var i = 0u; i < 8u; i += 1u) {
        let foot = terrain.ground_contacts[i];
        if foot.w == 0.0 { break; }
        let d = (world - foot.xyz) / abs(foot.w);
        if foot.w < 0.0 {
            // The wider, soft lobe follows a raised sole for a moment
            // after the tight contact under the heel has disappeared.
            let radius2 = dot(d.xz, d.xz);
            let lift2 = d.y * d.y;
            let sole = max(1.0 - radius2 - 2.8 * lift2, 0.0);
            let soft = max(1.0 - 0.35 * radius2 - 0.68 * lift2, 0.0);
            shade = max(shade, 0.46 * sole * sole + 0.24 * soft * soft);
            continue;
        }
        let r = dot(d, d * vec3<f32>(0.86, 7.5, 1.38));
        let umbra = max(1.0 - r, 0.0);
        let edge = max(1.0 - r * 0.38, 0.0);
        shade = max(shade, 0.42 * umbra * umbra + 0.23 * edge * edge);
    }
    return shade;
}

// Soft overlapping splash clusters avoid the square interpolation pattern
// of a value-noise lattice at enlarged waterfall landings. The caller moves
// this field only with the authenticated water phase. Wider unequal clusters
// overlap into foam patches instead of isolated dots. A nine-cell neighborhood
// covers their complete support; jitter stays within the middle half.
fn foam_clusters(p: vec2<f32>) -> f32 {
    let base = floor(p);
    var foam = 0.0;
    for (var z = -1; z <= 1; z = z + 1) {
        for (var x = -1; x <= 1; x = x + 1) {
            let cell = base + vec2<f32>(f32(x), f32(z));
            let jitter = vec2<f32>(mineral_hash(vec3<f32>(cell, 17.3)),
                mineral_hash(vec3<f32>(cell, 31.7)));
            let center = cell + vec2<f32>(0.25) + jitter * 0.5;
            let radius = mix(0.46, 0.95, mineral_hash(vec3<f32>(cell, 59.1)));
            let distance = length(p - center);
            foam = foam + 1.0 - smoothstep(radius * 0.20, radius, distance);
        }
    }
    return clamp(foam, 0.0, 1.0);
}

// The contacting faces of drifting plates form finite seams. The strength
// belongs to the pair, so a line keeps its width on either side of the join.
// Register everything in source pixels to keep the cracks still on a pan.
fn lake_pressure_field(p:vec2<f32>, footprint:f32)->vec2<f32> {
    let fold = water_noise_gradient(p * 0.022, 26.7);
    let hair = water_noise_gradient(p * 0.078, 119.4);
    let shift = vec2<f32>(fold.x - 0.5, 0.23 * fold.z) * 10.0
        + vec2<f32>(hair.x - 0.5, 0.24 * hair.y) * 2.1;
    let grid = (p + shift) / 131.0;
    let cell = floor(grid);
    let local = fract(grid);
    var a = vec4<f32>(0.0, 0.0, 12.0, 0.0);
    var b = a;
    for (var j = -1; j <= 1; j = j + 1) {
        for (var i = -1; i <= 1; i = i + 1) {
            let neighbor = vec2<f32>(f32(i), f32(j));
            let seed = mineral_hash(vec3<f32>(cell + neighbor, 19.3));
            let center = neighbor + vec2<f32>(0.10)
                + 0.80 * vec2<f32>(seed, fract(59.37 * seed));
            let v = center - local;
            let candidate = vec4<f32>(v, dot(v,v), seed);
            if candidate.z < a.z {
                b = a;
                a = candidate;
            } else if candidate.z < b.z {
                b = candidate;
            }
        }
    }
    let width = 65.5 * (b.z-a.z) / max(length(b.xy-a.xy), 0.1);
    let stress = fract(13.013 * (a.w + b.w));
    let pressure = smoothstep(0.22, 0.88, stress + 0.39 * (fold.x-0.5));
    let core = 0.09 + 0.21 * pressure + 0.12 * hair.x;
    let aa = clamp(footprint * 0.62, 0.055, 1.25);
    let resolved = 1.0 - smoothstep(1.15, 2.6, footprint);
    let line = 1.0 - smoothstep(core*0.38, core+aa, width);
    let shadow = 1.0 - smoothstep(core, core*2.45+aa, width);
    return vec2<f32>(line, shadow) * (0.07 + 0.92 * pressure) * resolved;
}

fn mineral_field(p: vec3<f32>) -> f32 {
    let cell = floor(p);
    let t = fract(p);
    let f = t * t * (vec3<f32>(3.0) - 2.0 * t);
    let a = mix(mineral_hash(cell), mineral_hash(cell + vec3<f32>(1.0, 0.0, 0.0)), f.x);
    let b = mix(mineral_hash(cell + vec3<f32>(0.0, 1.0, 0.0)), mineral_hash(cell + vec3<f32>(1.0, 1.0, 0.0)), f.x);
    let c = mix(mineral_hash(cell + vec3<f32>(0.0, 0.0, 1.0)), mineral_hash(cell + vec3<f32>(1.0, 0.0, 1.0)), f.x);
    let d = mix(mineral_hash(cell + vec3<f32>(0.0, 1.0, 1.0)), mineral_hash(cell + vec3<f32>(1.0, 1.0, 1.0)), f.x);
    return mix(mix(a, b, f.y), mix(c, d, f.y), f.z);
}

// Value-noise derivatives are evaluated analytically. No derivative of a
// conditionally sampled height and no finite-difference texture tripling.
// Cubic interpolation has a zero slope at cell boundaries; neighboring
// stone faces use the same world field rather than a restarted UV tile.
fn relief_field(p: vec3<f32>) -> vec4<f32> {
    let cell=floor(p);
    let t=fract(p);
    let f=t*t*(vec3<f32>(3.0)-2.0*t);
    let df=6.0*t*(vec3<f32>(1.0)-t);
    let a=mineral_hash(cell);
    let b=mineral_hash(cell+vec3<f32>(1.0,0.0,0.0));
    let c=mineral_hash(cell+vec3<f32>(0.0,1.0,0.0));
    let d=mineral_hash(cell+vec3<f32>(1.0,1.0,0.0));
    let e=mineral_hash(cell+vec3<f32>(0.0,0.0,1.0));
    let g=mineral_hash(cell+vec3<f32>(1.0,0.0,1.0));
    let h=mineral_hash(cell+vec3<f32>(0.0,1.0,1.0));
    let j=mineral_hash(cell+vec3<f32>(1.0,1.0,1.0));
    let ab=mix(a,b,f.x);
    let cd=mix(c,d,f.x);
    let eg=mix(e,g,f.x);
    let hj=mix(h,j,f.x);
    let lower=mix(ab,cd,f.y);
    let upper=mix(eg,hj,f.y);
    let gx=mix(mix(b-a,d-c,f.y),mix(g-e,j-h,f.y),f.z)*df.x;
    let gy=mix(cd-ab,hj-eg,f.z)*df.y;
    let gz=(upper-lower)*df.z;
    return vec4<f32>(gx,gy,gz,mix(lower,upper,f.z));
}
fn timber_relief(p:vec2<f32>) -> vec3<f32> {
    let cell=floor(p);
    let t=fract(p);
    let f=t*t*(vec2<f32>(3.0)-2.0*t);
    let df=6.0*t*(vec2<f32>(1.0)-t);
    let a=mineral_hash(vec3<f32>(cell,43.1));
    let b=mineral_hash(vec3<f32>(cell+vec2<f32>(1.0,0.0),43.1));
    let c=mineral_hash(vec3<f32>(cell+vec2<f32>(0.0,1.0),43.1));
    let d=mineral_hash(vec3<f32>(cell+vec2<f32>(1.0,1.0),43.1));
    let low=mix(a,b,f.x);
    let high=mix(c,d,f.x);
    return vec3<f32>(mix(b-a,d-c,f.y)*df.x,(high-low)*df.y,mix(low,high,f.y));
}
fn relief_fade(footprint:f32) -> f32 {
    // Fade before a wavelength becomes subpixel. The core relief still
    // reads at normal game zoom; pores disappear cleanly in a distant vista.
    return 1.0-smoothstep(0.30,0.85,footprint);
}
// Preserve the same light and dark strokes where a grass or dirt
// surface crosses the crown of a rock.
fn ground_grain(tone: f32, path: bool) -> vec3<f32> {
    if path {
        return mix(vec3<f32>(0.85, 0.81, 0.74), vec3<f32>(1.07, 1.05, 0.99),
            smoothstep(0.45, 1.45, tone));
    }
    return mix(vec3<f32>(0.80), vec3<f32>(1.16), smoothstep(0.45, 1.5, tone));
}

// Worn clearings and fresh grass share the same changing soil beneath
// them. Lay the strokes in the regional chart so a trail can cross a map
// join, curve through a shadow or pass behind the camera without a seam.
fn field_pigment(site: vec2<f32>, footprint: f32, turf: bool) -> vec3<f32> {
    let grain = mat2x2<f32>(vec2<f32>(0.8, 0.6), vec2<f32>(-0.6, 0.8));
    let q = grain * site;
    let fall = town_grain(q * vec2<f32>(0.099, 0.158));
    let hummock = town_grain(q.yx * vec2<f32>(0.43, 0.31) + vec2<f32>(4.3 * fall, 2.1));
    let wash = smoothstep(0.18, 0.85, 0.63 * fall + 0.37 * hummock);
    let loam = mix(vec3<f32>(0.79, 0.76, 0.73), vec3<f32>(1.10, 1.07, 1.01), wash);
    let grass = mix(vec3<f32>(0.67, 0.81, 0.94), vec3<f32>(1.14, 1.10, 0.90), wash);
    var color = select(loam, grass, turf);
    let sharp = relief_fade(footprint * 5.3);
    if sharp > 0.0 {
        let strokes = town_grain(q * vec2<f32>(2.7, 5.3) + vec2<f32>(hummock, fall) * 3.1);
        let growth = smoothstep(0.39, 0.76, hummock);
        let light = smoothstep(0.67, 0.87, strokes) * growth;
        let hollow = 1.0 - smoothstep(0.07, 0.29, strokes);
        let tips = select(vec3<f32>(0.19, 0.16, 0.14), vec3<f32>(0.29, 0.23, 0.08), turf);
        color += sharp * (tips * light - vec3<f32>(0.14, 0.11, 0.075) * hollow);
    }
    return color;
}

fn bounded_bump(normal:vec3<f32>,gradient:vec3<f32>) -> vec3<f32> {
    let tangent=gradient-normal*dot(normal,gradient);
    let bounded=tangent*min(1.0,0.32/max(length(tangent),0.0001));
    return normalize(normal-bounded);
}
// Cotangent frame converts directional, authored timber grain height into
// a physical world slope even on rotated posts and narrow roof supports.
fn relief_uv_gradient(normal:vec3<f32>,dx:vec3<f32>,dy:vec3<f32>,
    height_dx:f32,height_dy:f32) -> vec3<f32> {
    let r1=cross(dy,normal);
    let r2=cross(normal,dx);
    let det=dot(dx,r1);
    let safe=select(max(det,0.0000001),min(det,-0.0000001),det<0.0);
    return (r1*height_dx+r2*height_dy)/safe;
}

// The mineral coordinates follow the final sculpt, including sloping caps.
// Resolve each split in its own projection. Its dark core and paired bevels
// disappear together when the camera can no longer resolve the two lips.
fn split_rock(value: f32, gradient: vec3<f32>, dx: vec3<f32>, dy: vec3<f32>,
    width: f32) -> vec3<f32> {
    let span = abs(dot(gradient, dx)) + abs(dot(gradient, dy));
    let aa = min(0.16, 0.54 * span);
    let resolved = 1.0 - smoothstep(0.065, 0.26, span);
    let d = abs(value);
    let hollow = 1.0 - smoothstep(0.0, width + aa, d);
    let edge = smoothstep(0.0, width + aa, d)
        * (1.0 - smoothstep(width + aa, 2.6 * width + aa, d));
    return vec3<f32>(hollow, edge, sign(value) * 4.0 * hollow * (1.0 - hollow)) * resolved;
}

// Two nearest stone cores determine a shared fracture plane. Its normal
// points into the current block. The two sides of a split therefore catch
// opposite highlights even on a continuous, nearly horizontal cap.
fn rock_joint(site: vec2<f32>) -> vec4<f32> {
    let origin = floor(site);
    let local = fract(site);
    var near = vec2<f32>(5.0);
    var next = vec2<f32>(6.0);
    var seed = 0.0;
    for (var row = -1; row <= 1; row += 1) {
        for (var col = -1; col <= 1; col += 1) {
            let offset = vec2<f32>(f32(col), f32(row));
            let id = origin + offset;
            var hash = fract(vec3<f32>(id.x, id.y, id.x) * vec3<f32>(0.1031, 0.1030, 0.0973));
            hash += vec3<f32>(dot(hash, hash.yzx + vec3<f32>(33.33)));
            let jitter = fract((hash.xxy + hash.yzz) * hash.zyx);
            let d = offset + (vec2<f32>(0.11) + 0.78 * jitter.xy) - local;
            if dot(d, d) < dot(near, near) {
                next = near;
                near = d;
                seed = jitter.z;
            } else if dot(d, d) < dot(next, next) {
                next = d;
            }
        }
    }
    let axis = normalize(near - next);
    return vec4<f32>(axis, max(0.0, -0.5 * dot(near + next, axis)), seed);
}

struct CliffFinish {
    pigment: vec3<f32>,
    slope: vec3<f32>,
}

// A meadow or trail can tip down to the water between two shore
// drawings. Use a single cross-section across those joins. Dip the
// clay beds under the roots, keeping the fine cuts in the near field.
fn earthen_bank(p: vec3<f32>, dx: vec3<f32>, dy: vec3<f32>, frost: f32) -> CliffFinish {
    let fold_rate = vec3<f32>(0.61, 0.83, 0.51);
    let fold = relief_field(p * fold_rate + vec3<f32>(4.7, 1.8, 6.9));
    let clast_rate = vec3<f32>(3.17, 4.13, 3.53);
    let clast = relief_field(p * clast_rate + vec3<f32>(1.5, 13.8, 2.1));
    let pixel = max(length(dx), length(dy));
    let resolved = relief_fade(pixel * 3.6);
    let grit = (clast.w - 0.5) * resolved;
    let tilt = fold.xyz * fold_rate;
    let grain = clast.xyz * clast_rate * resolved;

    // The banks are soft till with occasional tilted slabs. Follow the
    // same shear around a point, breaking it up where roots hold the soil.
    let rake = vec2<f32>(0.14, -0.18);
    let axis = vec2<f32>(0.71, 0.53);
    let warp = vec2<f32>(0.29, -0.21);
    let cut = rock_joint((p.xz + rake * p.y) * axis + warp * (fold.w + 0.17 * grit));
    let planar = cut.xy * axis;
    let split = vec3<f32>(planar.x, dot(planar, rake), planar.y)
        + dot(cut.xy, warp) * (tilt + 0.17 * grain);
    let parting = split_rock(cut.z, split, dx, dy, 0.023);
    let intact = smoothstep(0.24, 0.71, 0.52 * fold.w + 0.48 * clast.w);
    let core = mix(0.5, cut.w, max(intact, smoothstep(0.0, 0.15, cut.z)));
    let dip = vec3<f32>(0.103, 1.18, -0.153);
    let bed = dot(p, dip) + fold.w * 0.67 + grit * 0.11 + core * 0.24;
    let normal = dip + tilt * 0.67 + grain * 0.11;
    let line = split_rock(fract(bed + 0.5) - 0.5, normal, dx, dy, 0.034);
    let lens = smoothstep(0.24, 0.66, 0.43 * clast.w + 0.27 * core + 0.30 * (1.0 - fold.w));
    let groove = max(line.x * lens, parting.x * intact);
    let lip = max(line.y * lens, parting.y * intact);
    let wear = smoothstep(0.07, 0.89, fold.w * 0.78 + core * 0.22 + 0.39 * grit);
    let pocket = smoothstep(0.08, 0.46, clast.w + 0.2 * fold.w);
    let damp = vec3<f32>(0.135, 0.109, 0.099);
    let silt = vec3<f32>(0.416, 0.299, 0.215);
    var pigment = mix(damp, silt, wear);
    pigment = mix(pigment, vec3<f32>(0.254, 0.265, 0.256), frost * 0.68 + 0.19 * core);
    pigment *= (0.93 + 0.37 * grit + 0.26 * lip - 0.37 * groove)
        * (1.0 - (1.0 - pocket) * relief_fade(pixel * 3.2) * 0.29);
    let slope = normal / max(length(normal), 0.0001) * (0.21 * line.z * lens)
        + split / max(length(split), 0.0001) * (0.25 * parting.z * intact)
        + clast.xyz * (0.177 * relief_fade(pixel * 3.6));
    return CliffFinish(pigment, slope);
}

// The hill streets expose courses of split basalt. Bed joints follow the
// horizontal datum across a corner. The cut ends switch to the adjoining
// face with its normal, including in the shadow of the stair cheeks.
fn wall_course(p: vec2<f32>, row: f32, axis: f32, grit: f32, pixel: f32) -> vec4<f32> {
    let pitch = 34.0 + 14.0 * mineral_hash(vec3<f32>(row, axis, 5.0));
    let shifted = p.x + row * 17.0 + grit * 1.27;
    let ashlar = floor(shifted / pitch);
    let seed = mineral_hash(vec3<f32>(ashlar, row, 12.0 + axis));
    let face = vec2<f32>(shifted - pitch * ashlar, p.y);
    let size = vec2<f32>(pitch, 17.5);
    let inset = min(face, size - face);
    let rim = min(inset.x, inset.y);
    let aa = clamp(pixel * 0.43, 0.18, 1.94);
    let mortar = 1.0 - smoothstep(0.48 - aa, 0.94 + aa, rim);
    let bevel = smoothstep(vec2<f32>(0.15), vec2<f32>(1.25), inset) *
        (vec2<f32>(1.0) - smoothstep(vec2<f32>(1.33), vec2<f32>(3.21 + aa), inset));
    return vec4<f32>(seed, mortar, bevel * sign(face - size * 0.5));
}

fn retaining_stone(stone: CliffFinish, p: vec3<f32>, dx: vec3<f32>, dy: vec3<f32>,
    normal: vec3<f32>, cover: f32) -> CliffFinish {
    let pixel = max(length(dx), length(dy));
    let grit = mineral_field(p * vec3<f32>(0.22, 0.087, 0.22)) - 0.5;
    let layer = (p.y + 2.69 + grit * 1.43) / 17.5;
    let y = fract(layer) * 17.5;
    let a = wall_course(vec2<f32>(p.x, y), floor(layer), 0.0, grit, pixel);
    let b = wall_course(vec2<f32>(p.z, y), floor(layer), 1.0, grit, pixel);
    let along = smoothstep(0.27, 0.78, abs(normal.x));
    let cut = mix(a, b, along);
    let resolved = 1.0 - smoothstep(1.3, 5.8, pixel);
    let bevel = vec3<f32>(a.z * (1.0 - along), cut.w, b.z * along) * resolved;
    let dressed = mix(vec3<f32>(0.158, 0.164, 0.203), vec3<f32>(0.34, 0.232, 0.204), cut.x);
    let seam = cut.y * (0.32 + 0.68 * resolved);
    let shade = (0.84 + 0.30 * cut.x + grit * 0.19 + bevel.y * 0.19) * (1.0 - 0.51 * seam);
    let tone = mix(stone.pigment, dressed, 0.47 - 0.32 * cover) * shade;
    let ice = smoothstep(0.44, 0.94, bevel.y + 0.31 * grit) * cover;
    let amount = 1.0 - smoothstep(0.58, 0.89, normal.y);
    let paint = mix(stone.pigment, mix(tone, vec3<f32>(0.69, 0.78, 0.92), ice), amount);
    return CliffFinish(paint, stone.slope * (1.0 - 0.51 * amount) + bevel * 0.32 * amount);
}

// The narrow public walk is part of the fitted crown. Running bond follows
// the map across joints and camera crops. Snow persists along mortar edges.
fn terrace_paving(stone: CliffFinish, p: vec3<f32>, dx: vec3<f32>, dy: vec3<f32>,
    cover: f32) -> CliffFinish {
    let pixel = max(length(dx), length(dy)) * 0.72;
    let grain = mineral_field(p * vec3<f32>(0.23, 0.094, 0.23)) - 0.5;
    let row = (p.z + 0.63 * grain) / 24.0;
    let tile = wall_course(vec2<f32>(0.72 * p.x, fract(row) * 17.5),
        floor(row), 2.0, grain, pixel);
    let resolved = 1.0 - smoothstep(1.9, 5.5, pixel);
    let cut = vec3<f32>(tile.z, 0.0, tile.w) * resolved;
    let joint = tile.y * (0.25 + 0.75 * resolved);
    let slab = mix(vec3<f32>(0.36, 0.32, 0.30), vec3<f32>(0.52, 0.47, 0.386), tile.x);
    let snow = cover * clamp(0.81 + 0.19 * joint + 0.28 * grain, 0.0, 1.0);
    let face = mix(slab, vec3<f32>(0.728, 0.833, 0.91), snow);
    let tone = (1.0 + 0.097 * grain + 0.094 * cut.z) * (1.0 - (0.37 - 0.23 * cover) * joint);
    return CliffFinish(mix(stone.pigment, face, 0.88) * tone, stone.slope * 0.14 + cut * 0.22);
}

// Bare beds, fault planes and glacial abrasion use the same continuous
// fields on all three axes. Mineral identity comes from the source habitat.
fn cliff_finish(p: vec3<f32>, dx: vec3<f32>, dy: vec3<f32>, n: vec3<f32>,
    kind: f32, deposit: f32, dust: f32, grain: f32, iron_shelf: bool, mine_face: bool) -> CliffFinish {
    let cover = max(0.0, deposit);
    let crown = smoothstep(0.23, 0.91, n.y);
    let wall = 1.0 - crown;
    let iron = max(select(0.0, 1.0, iron_shelf),
        smoothstep(0.0, 0.85, kind) * (1.0 - smoothstep(1.0, 1.94, kind)));
    let limestone = smoothstep(1.0, 1.98, kind) * (1.0 - smoothstep(2.0, 3.0, kind));
    let granite = smoothstep(2.0, 2.98, kind) * (1.0 - smoothstep(3.0, 4.0, kind));
    let basalt = smoothstep(3.0, 4.0, kind);
    let pixel = max(length(dx), length(dy));
    let resolved = relief_fade(pixel * 0.34);
    // Sample on a slanted set of axes. Rotate the analytic gradients
    // back to the mineral frame before using them to light the cuts.
    let axes = mat3x3<f32>(
        vec3<f32>(0.80, 0.0, 0.60),
        vec3<f32>(0.0, 1.0, 0.0),
        vec3<f32>(-0.60, 0.0, 0.80));
    let q = axes * p;
    let mass_scale = vec3<f32>(0.010, 0.018, 0.016);
    let mass = relief_field(q * mass_scale + vec3<f32>(4.9, 8.1, 0.7));
    let fold_scale = vec3<f32>(0.021, 0.048, 0.037);
    let fold = relief_field(q * fold_scale + vec3<f32>(1.1, 0.5, 2.7));
    let chip_scale = vec3<f32>(0.117, 0.152, 0.098);
    let chip = relief_field(p * chip_scale + vec3<f32>(7.3, 3.6, 5.2));
    let grit = (mineral_field(q * 0.48) - 0.5) * resolved;
    let parent = transpose(axes) * (mass.xyz * mass_scale);
    let tilt = transpose(axes) * (fold.xyz * fold_scale);
    let level = smoothstep(0.09, 0.91, mass.w * 0.83 + fold.w * 0.17);
    let fleck = (chip.w - 0.5) * 0.13 + grit * 0.076;
    // The core spacing is measured in authored ground cells. Glacial
    // slabs run wide, basalt columns are narrower and more upright.
    let frequency = mix(vec2<f32>(0.008, 0.013), vec2<f32>(0.013, 0.020), basalt)
        * (1.0 - 0.16 * granite);
    let rake = mix(vec2<f32>(0.23, -0.28), vec2<f32>(0.042, -0.075), basalt);
    let burr = vec2<f32>(0.044, -0.036);
    let warp = vec2<f32>(mass.w * 0.31, fold.w * 0.126)
        + burr * (chip.w - 0.5);
    let cut = rock_joint((q.xz + rake * p.y) * frequency + warp);
    let axis = cut.xy * frequency;
    let tear_dir = transpose(axes) * vec3<f32>(axis.x, dot(rake, axis), axis.y)
        + parent * (0.31 * cut.x) + tilt * (0.126 * cut.y)
        + chip.xyz * chip_scale * dot(cut.xy, burr);
    let parting = split_rock(cut.z, tear_dir, dx, dy, 0.012 + 0.011 * fold.w + 0.014 * basalt);
    // Fade the offset as well as the crevice where weather has worn
    // through a joint. The intact cap then reads as one continuous bed.
    let pressure = smoothstep(0.315, 0.645, 0.26 * chip.w + 0.38 * mass.w + 0.36 * (1.0 - fold.w));
    let joint = (0.98 - 0.21 * limestone + 0.08 * basalt)
        * pressure * (1.0 - crown * (0.49 - 0.17 * granite));
    let core = mix(0.5, cut.w, max(pressure, smoothstep(0.0, 0.19, cut.z)));
    // Dipping beds step across broken blocks. Weather erases sections
    // along the upper edge and leaves a lip just above each recess.
    let dip = mix(vec3<f32>(0.0029, 0.026, -0.0019),
        vec3<f32>(0.0064, 0.041, -0.0071), iron);
    let bend = (fold.w - 0.5) * 0.17 + (mass.w - 0.5) * 0.38;
    let shift = (core - 0.5) * 0.29;
    let bed = dot(p, dip) + bend + shift + (chip.w - 0.5) * 0.050;
    let gradient = dip + tilt * 0.17 + chip.xyz * chip_scale * 0.050 + parent * 0.38;
    let seam = fract(bed + 0.5) - 0.5;
    let separation = split_rock(seam, gradient, dx, dy, 0.049 + 0.034 * mass.w);
    let shelves = (0.028 + 0.95 * wall) * (1.0 - 0.78 * basalt - 0.61 * granite)
        * smoothstep(0.24, 0.66, 0.47 * fold.w + 0.34 * chip.w + 0.19 * mass.w);
    let crack = max(joint * parting.x, shelves * separation.x);
    let ledge = max(joint * parting.y, shelves * separation.y);
    let facet = (smoothstep(-0.25, 0.08, seam) - smoothstep(0.10, 0.50, seam)) * shelves;
    let weather = smoothstep(0.18, 0.86, fold.w + fleck + 0.060 * crown);
    let band = 0.061 + 0.41 * level + 0.255 * weather + 0.21 * facet + 0.15 * core;
    // The outer face of ochre sandstone weathers pale. Fracture cores
    // expose cooler parent rock. Jasper and basalt keep their own darks.
    var pigment = mix(vec3<f32>(0.226, 0.170, 0.122), vec3<f32>(0.48, 0.338, 0.213), band);
    let chalk = mix(vec3<f32>(0.172, 0.096, 0.065), vec3<f32>(0.535, 0.346, 0.207), band);
    pigment = mix(pigment, chalk, limestone);
    // Rust leaches out of thin, dipping layers of jasper in the host slate.
    let oxide = smoothstep(-0.33, -0.04, seam) * (1.0 - smoothstep(0.04, 0.21, seam));
    let host = mix(vec3<f32>(0.091, 0.079, 0.099), vec3<f32>(0.320, 0.175, 0.126), band);
    let ore = mix(host, vec3<f32>(0.476, 0.174, 0.077), oxide * (0.095 + 0.66 * wall)
        * smoothstep(0.18, 0.62, weather * 0.57 + level * 0.43));
    pigment = mix(pigment, ore, iron);
    // A level cut runs across the folded layers. Let broad patches of
    // slate carry narrower seams of red jasper out onto the walking plane.
    // These stop at worn sections and travel with the underlying faults.
    if iron * crown > 0.0 {
        let sweep = 1.91 * bed + 0.0084 * q.x + 0.064 * (chip.w - 0.5);
        let stripe = fract(sweep + 0.5) - 0.5;
        let exposed = smoothstep(0.31, 0.66, 0.47 * fold.w + 0.28 * (1.0 - mass.w)
            + 0.25 * chip.w + 0.08 * grit);
        let seam_width = 0.072 + 0.080 * core + min(pixel, 2.0) * 0.016;
        let red = 1.0 - smoothstep(0.014, seam_width, abs(stripe));
        let slate = 1.0 - smoothstep(0.042, 0.22, abs(stripe + 0.19));
        let ironstone = mix(pigment, vec3<f32>(0.055, 0.073, 0.091), slate * 0.69);
        let jasper = mix(vec3<f32>(0.275, 0.077, 0.038), vec3<f32>(0.625, 0.275, 0.115), weather);
        let flint = mix(ironstone, jasper, red * 0.78);
        pigment = mix(pigment, flint, iron * crown * exposed * (0.37 + 0.49 * resolved));
    }
    // Feldspar breaks up the gray shield in warm, weathered outcrops.
    // Keep a cool blue-gray in the recesses and an oxidized sunward skin.
    let feldspar = smoothstep(0.24, 0.78, 0.49 * level + 0.28 * weather
        + 0.23 * core + 0.08 * crown);
    let gneiss = mix(vec3<f32>(0.135, 0.151, 0.187), vec3<f32>(0.414, 0.381, 0.323), band);
    let shield = mix(gneiss, vec3<f32>(0.478, 0.263, 0.143), 0.70 * feldspar);
    pigment = mix(pigment, shield, granite);
    let column = mix(vec3<f32>(0.075, 0.094, 0.129), vec3<f32>(0.277, 0.314, 0.346), band);
    let patina = mix(column, vec3<f32>(0.301, 0.181, 0.121), 0.44 * feldspar);
    pigment = mix(pigment, patina, basalt);
    // Ochre and russet streaks follow individual beds through the slope.
    // Use a second, finer contour within each bed for bleached stone.
    let wash = smoothstep(-0.34, -0.08, seam) * (1.0 - smoothstep(-0.08, 0.16, seam));
    let oxide_wash = (0.21 + 0.45 * wall) * wash * (0.42 + 0.58 * weather);
    pigment *= mix(vec3<f32>(1.0), vec3<f32>(1.09, 0.79, 0.63), oxide_wash);
    let chalk_line = abs(seam - 0.153 + 0.021 * (chip.w - 0.5));
    let calcite = (1.0 - smoothstep(0.003, 0.039, chalk_line))
        * smoothstep(0.54, 0.77, chip.w * 0.37 + mass.w * 0.63);
    pigment = mix(pigment, vec3<f32>(0.76, 0.585, 0.382), calcite * 0.39 * resolved * wall);
    // Abraded high planes, a broken quartz seam and a cool exposed foot.
    let glaze = smoothstep(0.20, 0.89, n.y + fleck);
    pigment = mix(pigment, pigment * vec3<f32>(1.11, 1.11, 1.08)
        + vec3<f32>(0.026, 0.034, 0.043), glaze);
    let quartz = 1.0 - smoothstep(0.009, 0.045 + min(pixel, 1.5) * 0.015,
        abs(fold.w - 0.5 + 0.12 * (chip.w - 0.5) + 0.05 * grit));
    let vein = quartz * smoothstep(0.42, 0.72, chip.w) * resolved * (0.177 + 0.29 * granite);
    pigment = mix(pigment, vec3<f32>(0.82, 0.73, 0.58), vein);
    pigment *= (1.0 + fleck + 0.146 * ledge - 0.62 * crack - 0.14 * facet)
        * mix(1.0, grain, mix(0.18, 0.37, resolved));
    // Lichen gathers on flatter, sheltered faces in broken patches.
    // A live snowline covers it before the damp, shaded foot.
    let growth = mineral_field(q * vec3<f32>(0.022, 0.052, 0.030) + vec3<f32>(13.2));
    let pocket = growth * 0.70 + chip.w * 0.30 + grit * 0.17;
    let moss = smoothstep(0.57, 0.77, pocket + 0.21 * crack)
        * (0.19 + 0.81 * crown) * (0.66 - 0.37 * iron);
    let lichen = mix(vec3<f32>(0.101, 0.149, 0.065), vec3<f32>(0.313, 0.355, 0.151), weather);
    pigment = mix(pigment, lichen * (1.0 - 0.22 * crack), moss);
    // Superior's offshore stacks have graphite faces and polished shelves.
    // Soak the low joints, with a narrow, uneven splash line on the lip.
    // Mineral coordinates use 32 units per native cell, even after sculpting.
    if kind > 4.0 {
        let offshore = smoothstep(4.0, 4.9, kind);
        let strand = p.y + (fold.w - 0.5) * 13.0 + (chip.w - 0.5) * 5.2 + grit * 2.4;
        let wet = 1.0 - smoothstep(9.0, 26.0, strand - 7.0 * crack);
        let crest = smoothstep(26.0, 62.0, strand);
        let ribbons = q.x * 0.0067 + q.z * 0.017 + p.y * 0.0042
            + 0.32 * fold.w + 0.14 * core + 0.056 * chip.w;
        let vein_width = 0.028 + min(pixel, 2.0) * 0.015;
        let trace = 1.0 - smoothstep(0.0, vein_width, abs(fract(ribbons) - 0.5));
        let mineral = smoothstep(0.19, 0.65, 0.66 * weather + 0.34 * chip.w);
        let iron_lichen = smoothstep(0.595, 0.71, pocket + 0.04 * grit - 0.17 * crack);
        let crustose = mix(vec3<f32>(0.393, 0.255, 0.082), vec3<f32>(0.72, 0.474, 0.126), weather);
        let polished = mix(pigment, column * (0.75 + 0.39 * core), 0.18 + 0.22 * crown);
        let bloom = mix(polished, crustose, iron_lichen * crest * (0.18 + 0.49 * crown));
        let calcite_edge = mix(bloom, vec3<f32>(0.73, 0.68, 0.55), trace * mineral * 0.56 * resolved);
        let wash_line = (1.0 - smoothstep(0.0, 2.5, abs(strand - 23.0))) * (0.17 + 0.45 * chip.w);
        let slate = calcite_edge * (1.0 + 0.52 * wash_line - 0.22 * crack);
        pigment = mix(pigment, slate * mix(vec3<f32>(0.87, 0.93, 0.99),
            vec3<f32>(0.32, 0.45, 0.56), wet), offshore);
    }
    // The exposed stone walk can meet high grass on one side and
    // bare stone on the other. Carry soil and moss over the actual
    // grass contact with an uneven, weathered edge, below winter snow.
    let creep = max(-deposit, 0.0);
    let edge_break = (growth - 0.5) * 0.86 + (chip.w - 0.5) * 0.41 + grit * 0.17;
    let margin = max(creep, dust);
    let edge_mix = margin + edge_break * smoothstep(0.0, 0.34, margin)
        * (1.0 - 0.72 * smoothstep(0.64, 0.98, margin));
    let mat = smoothstep(0.14, 0.85, edge_mix) * crown;
    let soil = smoothstep(0.05, 0.39, edge_mix) * crown;
    let turf = mix(vec3<f32>(0.063, 0.103, 0.042), vec3<f32>(0.185, 0.344, 0.139),
        smoothstep(0.21, 0.81, growth + fleck + grit * 0.16));
    pigment = mix(pigment, pigment * vec3<f32>(0.83, 0.85, 0.69), soil);
    let clay = mix(vec3<f32>(0.39, 0.260, 0.150), vec3<f32>(0.62, 0.483, 0.291),
        smoothstep(0.16, 0.84, weather + grit * 0.41));
    let trail = smoothstep(-0.66, 0.42, dust - creep + fleck * 2.0);
    let fringe = mix(turf, clay, trail) * (1.0 + fleck - 0.21 * crack);
    pigment = mix(pigment, fringe, mat * 0.95);
    let snow_level = select(0.55, 0.43, mine_face);
    let snow = cover * smoothstep(snow_level, 0.95, n.y + 0.24 * pocket - 0.19 * crack);
    let ice = mix(vec3<f32>(0.55, 0.69, 0.82), vec3<f32>(0.92, 0.96, 1.0), growth);
    pigment = mix(pigment, vec3<f32>(0.154, 0.186, 0.211) + pigment * 0.52, cover * 0.68);
    pigment = mix(pigment, ice * (1.0 + 0.41 * fleck), snow);
    var slope = vec3<f32>(0.0);
@if(VOXEL_MATERIAL_LIGHTING) {
    slope = (normalize(gradient) * separation.z * shelves * 0.37
        + tear_dir * (parting.z * joint * 0.41 / max(length(tear_dir), 0.00001))
        + chip.xyz * (0.095 * resolved) + transpose(axes) * fold.xyz * 0.084)
        * (1.0 - 0.83 * snow);
}
    return CliffFinish(pigment, slope);
}

// Each layer follows the same fold through the face and crest. A wide
// bed can split, pinch out, or meet a diagonal joint. Alpha is the fraction
// of a damp mineral film, independent of water geometry and its animation.
fn cave_strata(rock: vec3<f32>, normal: vec3<f32>, base: vec3<f32>,
    floor_paint: bool, footprint: f32) -> vec4<f32> {
    let p = rock * 0.125;
    let fold = mineral_field(p * vec3<f32>(0.19, 0.23, 0.19));
    let scree = mineral_field(p * vec3<f32>(1.35, 1.95, 1.35) + vec3<f32>(13.7));
    let fine = 1.0 - smoothstep(0.43, 1.54, footprint);
    let warp = fold - 0.5;
    let burr = (scree - 0.5) * (0.55 + 0.45 * fine);
    if floor_paint && normal.y > 0.62 {
        // Sediment runs diagonally across the lane and splits around dry
        // stone. The faint edge of a drying patch catches the grazing light.
        let flow = vec2<f32>(p.x - p.z * 0.34, p.z + p.x * 0.34);
        let wash = mineral_field(vec3<f32>(flow.x * 0.23, 4.8, flow.y * 0.86 + warp * 2.8));
        let grit = mineral_field(vec3<f32>(flow.x * 3.64, 2.1, flow.y * 5.1));
        let grain = (grit - 0.5) * fine;
        let wet = wash * 0.58 + fold * 0.42 + burr * 0.14 + grain * 0.06;
        let film = smoothstep(0.63, 0.745, wet);
        let edge = (1.0 - smoothstep(0.006, 0.052, abs(wet - 0.646))) * fine;
        let chips = smoothstep(0.76, 0.88, grit) * smoothstep(0.43, 0.77, scree) * fine;
        let silt = 0.99 + warp * 0.21 + (wash - 0.5) * 0.145 + burr * 0.16 + grain * 0.162;
        let dust = base * (silt + edge * 0.09 + chips * 0.35);
        let damp = dust * vec3<f32>(0.68, 0.747, 0.80);
        return vec4<f32>(mix(dust, damp, film), film);
    }
    let cut = mineral_field(p * vec3<f32>(0.45, 0.35, 0.53) + vec3<f32>(4.2, 8.1, 0.0));
    let height = p.y + dot(p.xz, vec2<f32>(0.145, -0.079))
        + 1.61 * warp + 0.38 * (cut - 0.5) + 0.092 * burr;
    let layer = fract(height * 0.428 + 0.27);
    let bedding = min(layer, 1.0 - layer);
    let wall = 1.0 - 0.72 * abs(normal.y);
    let core = 1.0 - smoothstep(0.023, 0.117, bedding);
    let lip = 1.0 - smoothstep(0.016, 0.076, abs(layer - 0.135));
    let line = 1.0 - smoothstep(0.014, 0.067, abs(layer - 0.654 - warp * 0.5));
    let fracture = 1.0 - smoothstep(0.007, 0.045, abs(cut + 0.039 * burr - 0.32));
    let seam = smoothstep(0.32, 0.74, cut) * line * fine;
    let groove = (0.23 + 0.19 * cut) * core - 0.208 * lip + 0.176 * seam;
    let form = 1.0 + warp * 0.166 + burr * 0.191 + (cut - 0.5) * 0.147
        - wall * (groove + fracture * 0.213 * fine);
    let warm = vec3<f32>(1.074, 1.014, 0.943);
    let cool = vec3<f32>(0.916, 0.971, 1.067);
    let vein = smoothstep(0.61, 0.79, fold + burr * 0.13) * lip * fine;
    let tint = mix(warm, cool, smoothstep(0.3, 0.7, cut));
    let film = smoothstep(0.61, 0.86, fold - burr * 0.145) * (0.58 + 0.28 * core);
    let rock_color = base * (form - 0.13 * film) * tint;
    return vec4<f32>(rock_color + base * vec3<f32>(0.37, 0.32, 0.25) * vein, film);
}

struct WaterOptics {
    color: vec3<f32>,
    normal: vec3<f32>,
    fresnel: f32,
    glint: f32,
    caustic: f32,
    contact: vec2<f32>,
}

struct WaterResponse {
    slope: vec2<f32>,
    bank: vec2<f32>,
    focus: f32,
    crest: f32,
}

// Use the same four filtered samples for the wave normal, the obstacle
// normal and the short bright face of a displaced patch of water.
fn retained_water_optics(map: vec2<f32>, blend: f32, depth: f32, pixel: f32,
    distance: f32, flowing: bool) -> WaterResponse {
    var field: WaterResponse;
    let offset = abs(map - terrain.water_chart.zw);
    let nearby = terrain.water_motion.z > 0.0 && max(offset.x,offset.y) < 24.0;
    if !nearby && !(distance < 2.5 && (flowing || terrain.water_style.w > 0.39)) {
        return field;
    }
    // Let small wind facets bend a long moving pressure front by less
    // than half a sample. Never move the obstacle gradient at the bank.
    var probe = map;
    if nearby && terrain.water_deep.w > 3.5 && distance > 0.45 && pixel < 0.23 {
        let p = map + terrain.water_chart.xy;
        let gust = vec2<f32>(dot(p,vec2<f32>(1.34,2.81)),dot(p,vec2<f32>(2.23,-1.17)));
        let fade = smoothstep(0.45,1.6,distance)*(1.0-smoothstep(0.07,0.23,pixel));
        probe += sin(gust)*fade*0.088;
    }
    let uv = (probe-terrain.water_bounds.xy)/max(terrain.water_bounds.zw,vec2<f32>(1.0));
    if min(uv.x,uv.y) < 0.0 || max(uv.x,uv.y) > 1.0 { return field; }
    let texel = 1.0/vec2<f32>(textureDimensions(water_shore));
    let cell = terrain.water_bounds.zw*texel;
    let left = textureSampleLevel(water_shore, water_shore_sampler, uv-vec2<f32>(texel.x,0.0),0.0);
    let right = textureSampleLevel(water_shore, water_shore_sampler, uv+vec2<f32>(texel.x,0.0),0.0);
    let back = textureSampleLevel(water_shore, water_shore_sampler, uv-vec2<f32>(0.0,texel.y),0.0);
    let front = textureSampleLevel(water_shore, water_shore_sampler, uv+vec2<f32>(0.0,texel.y),0.0);
    let gradient = vec2<f32>(right.r-left.r,front.r-back.r);
    field.bank = gradient/max(length(gradient),0.014);
    if !nearby { return field; }
    // A cascade-only phase change cannot replay the last pool transition.
    // The pressure is already behind the displayed hull when a source
    // frame arrives. Favor the new slope early without extrapolating it.
    let response = select(blend,blend*(2.0-blend),terrain.water_deep.w > 3.5);
    let t = select(1.0,response,terrain.water_phase.z > 0.0);
    let ba = vec2<f32>(t,1.0-t)*terrain.water_motion.z;
    let resolved = 1.0-smoothstep(0.12,0.36,pixel);
    field.slope = vec2<f32>(dot((right-left).ba,ba),dot((front-back).ba,ba))
        * resolved/(2.0*cell);
    field.crest = (dot((left+right+front+back).ba,ba)*0.25
        - (128.0/255.0)*terrain.water_motion.z)*resolved;
    // A single curvature estimate suffices in a shallow, elevated view.
    // Skip its center tap on deep or unresolved water.
    if terrain.water_style.w < 0.39 && depth < 3.6 && pixel < 0.23 {
        let center = textureSampleLevel(water_shore, water_shore_sampler, uv, 0.0);
        let laplace = dot((left+right+front+back-4.0*center).ba,ba)/(cell.x*cell.y);
        field.focus = clamp(-laplace*(0.066+depth*0.087),-0.4,0.9)*resolved;
    }
    return field;
}

// Contact includes fitted rock feet; broad depth tint follows actual land.
fn shore_distances(map: vec2<f32>) -> vec2<f32> {
    if min(terrain.water_bounds.z, terrain.water_bounds.w) < 1.0 { return vec2<f32>(8.0); }
    let uv = (map - terrain.water_bounds.xy) / terrain.water_bounds.zw;
    // Outside a retained grid there is no evidence of a bank. Clamping a dry
    // border texel into unknown water would create a moving foam curtain.
    if min(uv.x, uv.y) < 0.0 || max(uv.x, uv.y) > 1.0 { return vec2<f32>(8.0); }
    return max((textureSampleLevel(water_shore, water_shore_sampler, uv, 0.0).rg
        * 2.0 - 1.0) * 8.0, vec2<f32>(0.0));
}

// Pools, lakes and seas share a level surface. Depth tint and a quiet bank
// edge describe the water without rolling normals, crests or moving bands.
fn pool_optics(map: vec2<f32>, distance: f32, depth_distance: f32, deep: vec3<f32>,
    shallow: vec3<f32>, crest: vec3<f32>, style: vec4<f32>, view: vec3<f32>) -> WaterOptics {
    let cloud = mineral_field(vec3<f32>(map * 0.085, 91.3));
    let normal = vec3<f32>(0.0, 1.0, 0.0);
    let fresnel = 0.025 + 0.975 * pow(1.0 - clamp(dot(normal, view), 0.0, 1.0), 5.0);
    let shallows = 1.0 - smoothstep(0.15, 3.5, depth_distance);
    let basin_tone = (cloud - 0.5) * 0.08;
    var color = mix(deep, shallow,
        clamp(0.16 + shallows * 0.68 + basin_tone, 0.03, 0.96));
    let edge = 1.0 - smoothstep(0.02, 0.09, distance);
    color = mix(color, mix(shallow, crest, 0.35), edge * style.z * 0.25);
    var result: WaterOptics;
    result.color = color;
    result.normal = normal;
    result.fresnel = fresnel;
    result.glint = 0.0;
    result.caustic = 0.0;
    return result;
}

// Actual 8px source-cell contour of the two Route 4 formal basins.
// The old rectangular broad/narrow approximation introduced a sharp
// discontinuity exactly at x52 and x64: the edge distance jumped from
// almost zero to three tiles across an interior line. This produced giant
// pale rectangular shelves inside the pool. Sample the true wet/dry
// boundary instead, including the short stepped shoulders and corner caps.
// Native effective water wings, two genuine FLOOR piers and the
// surviving perimeter ornament. The 24 corners are source-cell exact.
const FORMAL_NORTH_BOUNDARY: array<vec2<f32>,24> = array<vec2<f32>,24>(
    vec2<f32>(48.0,16.0), vec2<f32>(49.0,16.0), vec2<f32>(49.0,14.0),
    vec2<f32>(50.0,14.0), vec2<f32>(50.0,13.0), vec2<f32>(66.0,13.0),
    vec2<f32>(66.0,14.0), vec2<f32>(67.0,14.0), vec2<f32>(67.0,16.0),
    vec2<f32>(68.0,16.0), vec2<f32>(68.0,20.0), vec2<f32>(64.0,20.0),
    vec2<f32>(64.0,24.0), vec2<f32>(68.0,24.0), vec2<f32>(68.0,32.0),
    vec2<f32>(64.0,32.0), vec2<f32>(64.0,34.0), vec2<f32>(52.0,34.0),
    vec2<f32>(52.0,32.0), vec2<f32>(48.0,32.0), vec2<f32>(48.0,24.0),
    vec2<f32>(52.0,24.0), vec2<f32>(52.0,20.0), vec2<f32>(48.0,20.0)
);
const FORMAL_SOUTH_BOUNDARY: array<vec2<f32>,12> = array<vec2<f32>,12>(
    vec2<f32>(49.0,44.0), vec2<f32>(52.0,44.0), vec2<f32>(52.0,42.0),
    vec2<f32>(64.0,42.0), vec2<f32>(64.0,44.0), vec2<f32>(67.0,44.0),
    vec2<f32>(67.0,54.0), vec2<f32>(66.0,54.0), vec2<f32>(66.0,55.0),
    vec2<f32>(50.0,55.0), vec2<f32>(50.0,54.0), vec2<f32>(49.0,54.0)
);
fn formal_boundary_distance(p: vec2<f32>, boundary: array<vec2<f32>,12>) -> f32 {
    var closest_squared = 16384.0;
    for (var i=0u; i<12u; i=i+1u) {
        let a = boundary[i];
        let b = boundary[(i+1u)%12u];
        let segment = b-a;
        let delta = p-a;
        let along = clamp(dot(delta,segment)/dot(segment,segment),0.0,1.0);
        let nearest = delta-segment*along;
        closest_squared = min(closest_squared,dot(nearest,nearest));
    }
    return sqrt(closest_squared);
}
fn formal_pool_edge(p: vec2<f32>) -> f32 {
    if p.y < 39.0 {
        var closest_squared=16384.0;
        for (var i=0u;i<24u;i=i+1u) {
            let a=FORMAL_NORTH_BOUNDARY[i];
            let b=FORMAL_NORTH_BOUNDARY[(i+1u)%24u];
            let segment=b-a;
            let delta=p-a;
            let t=clamp(dot(delta,segment)/dot(segment,segment),0.0,1.0);
            let nearest=delta-segment*t;
            closest_squared=min(closest_squared,dot(nearest,nearest));
        }
        return sqrt(closest_squared);
    }
    // The original southern WALL ornament now carries a shallow curved
    // landscape. The native raw contour remains a strict outer bound.
    let u=(p.x-58.0)/9.0;
    let center=48.3+0.40*u+0.14*sin(3.14159265*u);
    let width_factor=6.9+0.65*u;
    let exponent=1.6+0.72*clamp((u+0.55)/1.1,0.0,1.0);
    let v=abs((p.y-center)/width_factor);
    let curved=max(0.0,(1.0-sqrt(u*u+pow(v,exponent)))*6.7);
    return min(formal_boundary_distance(p, FORMAL_SOUTH_BOUNDARY),curved);
}

// Value and analytic gradient of a map-anchored random field. Quintic
// interpolation keeps slopes and their derivatives continuous at cell edges;
// independent seeds decorrelate wave groups without per-frame random jitter.
fn water_noise_gradient(p: vec2<f32>, seed: f32) -> vec3<f32> {
    let cell = floor(p);
    let t = fract(p);
    let f = t*t*t*(t*(t*6.0-vec2<f32>(15.0))+vec2<f32>(10.0));
    let df = 30.0*t*t*(t-vec2<f32>(1.0))*(t-vec2<f32>(1.0));
    let a = mineral_hash(vec3<f32>(cell, seed));
    let b = mineral_hash(vec3<f32>(cell+vec2<f32>(1.0,0.0), seed));
    let c = mineral_hash(vec3<f32>(cell+vec2<f32>(0.0,1.0), seed));
    let d = mineral_hash(vec3<f32>(cell+vec2<f32>(1.0), seed));
    let lower = mix(a,b,f.x);
    let upper = mix(c,d,f.x);
    return vec3<f32>(mix(lower,upper,f.y),
        mix(b-a,d-c,f.y)*df.x, (upper-lower)*df.y);
}

// Ripples on proven regional water. Spatial phase warping bends each carrier
// independently; random envelopes break its crests into unequal wave groups.
// The normal includes both derivatives so reflections follow the same waves.
// Source-driven, integer phase rates keep motion paused and TAU wraps seamless.
fn coastal_wave_packet(p: vec2<f32>, direction: vec2<f32>, frequency: f32,
    cross_frequency: f32, phase: f32, cross_phase: f32, seed: f32,
    pixel: f32) -> vec3<f32> {
    let across = vec2<f32>(-direction.y, direction.x);
    let warp = water_noise_gradient(p*(frequency*0.23), seed);
    let carrier = dot(p,direction)*frequency + (warp.x-0.5)*4.0 + phase + seed;
    let carrier_slope = direction + warp.yz*(0.23*4.0);
    let group_scale = vec2<f32>(frequency*0.12, cross_frequency*0.28);
    let group = water_noise_gradient(vec2<f32>(dot(p,direction),dot(p,across))*group_scale
        + vec2<f32>(sin(cross_phase),cos(cross_phase))*0.35, seed+19.19);
    let envelope = 0.25 + 0.95*group.x*group.x;
    let envelope_slope = (direction*group.y*group_scale.x + across*group.z*group_scale.y)
        * (1.90*group.x/frequency);
    let gradient = carrier_slope*envelope*cos(carrier) + envelope_slope*sin(carrier);
    // Warping can locally shorten a wave. Filter its actual frequency before
    // it falls below a pixel, including the low-frequency swell at far zoom.
    let filtered = 1.0-smoothstep(0.3,1.2,pixel*frequency*max(1.0,length(carrier_slope)));
    return vec3<f32>(envelope*sin(carrier),gradient)*filtered;
}

// Two independent envelopes in quadrature let even nearby facets carry
// different phases. Both have zero mean so no long stripe survives averaging.
// Compute their slopes with the same four-corner gradients as a coastal packet.
fn lake_wavelet(p: vec2<f32>, direction: vec2<f32>, frequency: f32,
    phase: f32, seed: f32, pixel: f32) -> vec3<f32> {
    let along = vec2<f32>(dot(p, direction), dot(p, vec2<f32>(-direction.y, direction.x)));
    let q = along * frequency;
    let a = water_noise_gradient(q * 0.38, seed);
    let b = water_noise_gradient(q * 0.38 + vec2<f32>(2.51, 1.63), seed + 19.19);
    let angle = q.x * 0.81 + phase;
    let s = sin(angle);
    let c = cos(angle);
    let height = (a.x - 0.5) * s + (b.x - 0.5) * c;
    let slope = (a.yz * s + b.yz * c) * 0.38
        + vec2<f32>(((a.x - 0.5) * c - (b.x - 0.5) * s) * 0.81, 0.0);
    let gradient = direction * slope.x + vec2<f32>(-direction.y, direction.x) * slope.y;
    let resolved = 1.0 - smoothstep(0.27, 1.05, pixel * frequency);
    return vec3<f32>(height, gradient) * (1.38 * resolved);
}

// The broad shelf follows real land, not every rock foot. Sample it along
// the refracted view ray so gravel stays on the bed as the surface bends.
// Alpha carries the focused sunlight, applied after the scene shadow test.
fn lake_shelf(map: vec2<f32>, path: f32, refracted: vec3<f32>, swell: f32,
    ripple: f32, pixel: f32) -> vec4<f32> {
    let deep = terrain.water_deep.rgb * 0.72;
    let silver = terrain.water_foam.rgb;
    let bed = map + refracted.xz * min(path * 0.22, 0.7);
    let axis = vec2<f32>(bed.x * 0.8 - bed.y * 0.6, bed.x * 0.6 + bed.y * 0.8);
    let bar = town_grain(axis * vec2<f32>(0.26, 0.52));
    // Red light fades first through a clear shelf. Vary the submerged
    // slope with the gravel bars, but leave the actual waterline fixed.
    let depth = path * (0.53 + bar * 0.94);
    let boreal = terrain.water_deep.w > 4.5;
    // Cedar-stained shallows show warm stone close to the surface.
    // They fall to cool ink blue over the deeper channels.
    let absorption = select(vec3<f32>(1.20, 0.49, 0.62), vec3<f32>(1.34, 0.73, 0.92), boreal);
    let transmission = exp(-depth * absorption);
    let shoal = select(vec3<f32>(0.12, 0.29, 0.20), vec3<f32>(0.179, 0.179, 0.076), boreal);
    let shallows = deep * vec3<f32>(1.0, 1.28, 0.70) + silver * shoal;
    var body = mix(deep, shallows, transmission);
    body *= 0.93 + bar * 0.13 + swell * 0.095;
    var focus = 0.0;
    if depth < 3.6 {
        let resolved = 1.0 - smoothstep(0.07, 0.25, pixel);
        var gravel = 0.5;
        if resolved > 0.0 {
            gravel = town_grain(axis * vec2<f32>(3.8, 6.2));
        }
        let sand = silver * vec3<f32>(0.46, 0.49, 0.27);
        let fringe = 1.0 - smoothstep(0.0, 0.75 + bar * 0.92, depth);
        body = mix(body, sand, fringe * (0.32 + (gravel - 0.5) * resolved * 0.47));
        // Only short intersecting wave faces concentrate light. Following
        // the gravel's contour would engrave an unmoving web on the bottom.
        let focus_band = smoothstep(0.13, 0.51, ripple - swell * 0.42);
        focus = focus_band * resolved * transmission.y * (1.0 - smoothstep(2.4, 3.6, depth)) * 0.17;
    }
    return vec4<f32>(body, focus);
}

// Continuous native weather marker: sign is reduced-motion policy,
// magnitude contains actual rain intensity and native forecast bits.
fn water_weather_bits() -> u32 {
    return u32(floor(max(0.0,abs(terrain.water_motion.w)-1.0)/2.0));
}
fn water_cloud_cover() -> f32 {
    return clamp(abs(terrain.water_motion.w)-1.0-f32(water_weather_bits())*2.0,0.0,1.0);
}
fn water_aurora_active() -> bool {return (water_weather_bits()&1u)!=0u;}
fn water_raining() -> bool {return (water_weather_bits()&2u)!=0u;}

// The directional maps use orthographic, reversed depth. Estimate the caster
// separation on the receiver plane, so a sloping roof doesn't shadow itself
// and the edge stays sharp where a post meets the floor. Keep Bevy's filtered
// contact and cascade transitions wherever the wider lobe isn't resolved.
@if(VOXEL_MATERIAL_LIGHTING && VOXEL_HDR && !PREPASS_PIPELINE && !NO_ARRAY_TEXTURES_SUPPORT && !WEBGL2)
fn penumbra(light_id: u32, world: vec4<f32>, normal: vec3<f32>, view_z: f32,
    contact: f32, spread: f32, cell: f32) -> f32 {
    let light = &mesh_view_bindings::lights.directional_lights[light_id];
    let facing = dot(normal, (*light).direction_to_light);
    let index = get_cascade_index(light_id, view_z);
    if facing <= 0.24 || index >= (*light).num_cascades { return contact; }
    let cascade = &(*light).cascades[index];
    let texel = (*cascade).texel_size;
    let limit = min(12.0, min(0.42, 4.0 * spread) * cell / texel);
    if limit <= 2.5 { return contact; }
    let bias = normal * ((*light).shadow_normal_bias * texel)
        + (*light).direction_to_light * (*light).shadow_depth_bias;
    let local = world_to_directional_light_local(light_id, index, world + vec4<f32>(bias, 0.0));
    let size = vec2<f32>(textureDimensions(mesh_view_bindings::directional_shadow_textures));
    let center = local.xy * size;
    let border = min(center, size - center);
    let margin = min(border.x, border.y) - limit - 1.0;
    if local.w == 0.0 || margin <= 0.0 { return contact; }
    // Return to the stock cascade blend on both sides of every split.
    let overlap = (*light).cascades_overlap_proportion;
    let fade = max((*cascade).far_bound * overlap, texel);
    var edge = smoothstep(0.0, fade, (*cascade).far_bound + view_z)
        * smoothstep(0.0, limit, margin);
    if index > 0u {
        let near = (*light).cascades[index - 1u].far_bound;
        edge *= smoothstep(0.0, max(near * overlap, texel), -view_z - near);
    }

    // Project a unit displacement along the light to convert depth differences
    // to world units. Project the normal onto the two shadow texture axes to
    // get the receiver's change in depth per texel, including the flipped Y.
    let clip = (*cascade).clip_from_world;
    let depth_scale = (clip * vec4<f32>((*light).direction_to_light, 0.0)).z;
    let normal_uv = (clip * vec4<f32>(normal, 0.0)).xy * vec2<f32>(0.5, -0.5) * size;
    let slope = -normal_uv * (texel * texel * depth_scale / facing);
    let layer = i32((*light).depth_texture_base_index + index);
    let probes = array<vec2<f32>, 5>(vec2<f32>(0.0), vec2<f32>(0.68, 0.28),
        vec2<f32>(-0.28, 0.68), vec2<f32>(-0.68, -0.28), vec2<f32>(0.28, -0.68));
    var total = 0.0;
    var weight = 0.0;
    for (var i = 0u; i < 5u; i += 1u) {
        let pixel = floor(center + probes[i] * limit);
        let receiver = local.z + dot(slope, pixel + 0.5 - center);
        let blocker = textureLoad(mesh_view_bindings::directional_shadow_textures,
            vec2<i32>(pixel), layer, 0);
        let gap = max(blocker - receiver, 0.0) / max(depth_scale, 0.000001);
        let radius = min(gap * spread / texel, limit);
        let w = smoothstep(0.0, 1.0, radius);
        total += radius * w;
        weight += w;
    }
    let width = total / max(weight, 1.0);
    if width <= 2.0 { return contact; }

    // Opposite tap pairs keep the soft shadow centered. A fixed pattern in
    // light space needs neither a frame seed nor a temporal history buffer.
    let disk = array<vec2<f32>, 8>(
        vec2<f32>(0.23, 0.06), vec2<f32>(-0.14, 0.34),
        vec2<f32>(0.38, -0.30), vec2<f32>(0.35, 0.49),
        vec2<f32>(-0.68, 0.13), vec2<f32>(0.05, -0.77),
        vec2<f32>(0.73, 0.43), vec2<f32>(-0.63, 0.71));
    var light_sum = 0.0;
    for (var i = 0u; i < 8u; i += 1u) {
        let offset = disk[i] * width;
        let dz = dot(slope, offset);
        light_sum += sample_shadow_map_hardware(local.xy + offset / size, local.z + dz, layer);
        light_sum += sample_shadow_map_hardware(local.xy - offset / size, local.z - dz, layer);
    }
    let blend = smoothstep(2.0, 4.5, width) * smoothstep(0.24, 0.52, facing);
    return mix(contact, light_sum * (1.0 / 16.0), 0.88 * blend * edge);
}

// Only adjacent, differently oriented faces form a corner. A distant wall
// seen past a post, a change of paint and the clear sky contribute nothing.
// Use the strongest pair so diagonal edges don't receive two highlights.
// XYZ rounds the light across a convex join, W holds its edge contrast.
// Never move the surface used for depth, reflections or shadow lookup.
@if(VOXEL_MATERIAL_LIGHTING && VOXEL_HDR && DEPTH_PREPASS && NORMAL_PREPASS && !MULTISAMPLED && !PREPASS_PIPELINE)
fn corner_light(frag: vec4<f32>, world: vec3<f32>, normal: vec3<f32>,
    pixel: f32, cell: f32, sun: vec3<f32>, direct: f32, exterior: bool) -> vec4<f32> {
    let resolved = 1.0 - smoothstep(0.048, 0.105, pixel / cell);
    if resolved <= 0.0 { return vec4<f32>(normal, 1.0); }
    let viewport = mesh_view_bindings::view.viewport;
    // The second ring reaches past a single pixel on near, sunlit trim.
    // Fade it out in source units before e.g. two window bars can meet.
    let wide = select(0.0, 1.0 - smoothstep(0.028, 0.059, pixel / cell), exterior);
    let taps = array<vec2<f32>, 8>(vec2<f32>(1.0, 0.0), vec2<f32>(-1.0, 0.0),
        vec2<f32>(0.0, 1.0), vec2<f32>(0.0, -1.0),
        vec2<f32>(2.0, 0.0), vec2<f32>(-2.0, 0.0),
        vec2<f32>(0.0, 2.0), vec2<f32>(0.0, -2.0));
    var ridge = 0.0;
    var joint = 0.0;
    var rounding = vec3<f32>(0.0);
    var total = 0.0;
    let count = select(4u, 8u, wide > 0.0);
    for (var i = 0u; i < count; i += 1u) {
        let xy = frag.xy + taps[i];
        if any(xy < viewport.xy) || any(xy >= viewport.xy + viewport.zw) { continue; }
        var sample_pos = vec4<f32>(xy, 0.0, 1.0);
        // Most taps lie on the same plane. Reject them before fetching
        // depth and reconstructing a second world position.
        let neighbor = prepass_normal(sample_pos, 0u);
        let alignment = dot(normal, neighbor);
        if alignment > 0.90 || alignment < -0.48 { continue; }
        sample_pos.z = prepass_depth(sample_pos, 0u);
        if sample_pos.z <= 0.0 { continue; }
        let reach = select(1.0, 2.0, i >= 4u);
        let delta = (position_ndc_to_world(frag_coord_to_ndc(sample_pos)) - world) / (pixel * reach);
        let span = dot(delta, delta);
        if span > 10.0 || abs(dot(normal, delta)) < 0.035 { continue; }
        let bend = dot(neighbor - normal, delta);
        let falloff = select(1.0, wide * 0.40, i >= 4u);
        let proximity = falloff * (1.0 - smoothstep(2.5, 10.0, span))
            * (1.0 - smoothstep(0.20, 0.90, alignment));
        if bend > 0.0 {
            let bevel = normalize(normal + neighbor);
            let key = max(dot(bevel, sun), 0.0) * direct;
            let sky = clamp(0.5 + 0.5 * bevel.y, 0.0, 1.0);
            let weight = proximity * smoothstep(0.055, 0.70, bend);
            rounding += weight * (bevel - normal);
            total += weight;
            ridge = max(ridge, proximity * smoothstep(0.18, 1.05, bend)
                * (0.09 * sky + 0.22 * key));
        } else {
            joint = max(joint, proximity * smoothstep(0.18, 1.05, -bend));
        }
    }
    let rounded = normalize(normal + rounding * (0.78 * resolved / max(total, 1.0)));
    let seam = select(0.21, 0.26, exterior);
    return vec4<f32>(rounded, 1.0 + resolved * (ridge - seam * joint));
}

// The shore field knows where land meets water, but a dock or overhanging
// bank can also hide the sky above it. Project a short cone up the reflection
// ray into the existing depth prepass. Only nearby geometry above the sheet
// can block it. Distant, off-screen and submerged samples retain the sky.
@if(VOXEL_MATERIAL_LIGHTING && VOXEL_HDR && DEPTH_PREPASS && NORMAL_PREPASS && !MULTISAMPLED && !PREPASS_PIPELINE)
fn reflected_cover(world: vec4<f32>, view: vec3<f32>, normal: vec3<f32>,
    cell: f32, pixel: f32) -> f32 {
    let resolved = 1.0 - smoothstep(0.075, 0.16, pixel / cell);
    if resolved <= 0.0 { return 0.0; }
    let ray = reflect(-view, normal);
    if ray.y <= 0.0 { return 0.0; }
    let viewport = mesh_view_bindings::view.viewport;
    let start = mesh_view_bindings::view.clip_from_world * world;
    let step_clip = mesh_view_bindings::view.clip_from_world * vec4<f32>(ray * cell, 0.0);
    let steps = array<f32, 8>(0.07, 0.16, 0.30, 0.52, 0.83, 1.28, 1.94, 2.86);
    var cover = 0.0;
    for (var i = 0u; i < 8u; i += 1u) {
        let clip = start + step_clip * steps[i];
        if clip.w <= 0.0 { break; }
        let uv = clip.xy / clip.w * vec2<f32>(0.5, -0.5) + 0.5;
        let border = min(uv, 1.0 - uv) * viewport.zw;
        if min(border.x, border.y) <= 0.0 { break; }
        let xy = floor(viewport.xy + uv * viewport.zw) + 0.5;
        var sample_pos = vec4<f32>(xy, 0.0, 1.0);
        sample_pos.z = prepass_depth(sample_pos, 0u);
        if sample_pos.z <= 0.0 { continue; }
        let delta = (position_ndc_to_world(frag_coord_to_ndc(sample_pos)) - world.xyz) / cell;
        let along = dot(delta, ray);
        if delta.y <= 0.01 || along <= 0.0 { continue; }
        let miss = length(delta - ray * along);
        let radius = 0.07 + 0.27 * along;
        let hit = (1.0 - smoothstep(0.22 * radius, radius, miss))
            * smoothstep(0.01, 0.13, delta.y) * (1.0 - smoothstep(0.7, 3.3, along));
        cover = max(cover, hit * smoothstep(0.0, 12.0, min(border.x, border.y)));
        if cover >= 1.0 { break; }
    }
    return cover * resolved * smoothstep(0.0, 0.22, ray.y);
}

// Sparse expanding rain circles: one deterministic seed per world-space
// cell, staggered phase, limited radius and pixel-footprint attenuation.
// They affect the optical normal, not collision or the retained water plane.
fn rain_ripple(map:vec2<f32>,phase:f32,pixel:f32) -> vec3<f32> {
    if !water_raining() {return vec3<f32>(0.0);}
    let p=map*0.76;
    let cell=floor(p);
    let seed=town_grain(cell+vec2<f32>(7.4,12.3));
    let drift=vec2<f32>(town_grain(cell+vec2<f32>(17.6,2.1)),town_grain(cell+vec2<f32>(-9.4,24.6)));
    let center=vec2<f32>(0.37)+drift*0.26;
    let v=fract(p)-center;
    let radius=length(v);
    let age=fract(phase*0.15915494+seed);
    let reach=0.06+age*0.26;
    let envelope=sin(age*3.14159265);
    let ripple_lod=1.0-smoothstep(0.06,0.28,pixel);
    let intensity=water_cloud_cover()*envelope*ripple_lod;
    let ring=exp(-abs(radius-reach)*28.0);
    let slope=sin((radius-reach)*38.0)*ring;
    let direction=v/max(radius,0.001);
    return vec3<f32>(direction*slope*intensity,ring*intensity);
}

// The two distances locate a moving ripple in the bed. Keep the tangent
// in world space so turning the camera cannot reverse the highlights.
struct Stream {
    course: vec4<f32>,
    half_width: f32,
    from_head: f32,
    past_lip: f32,
    drop_length: f32,
    spillway: bool,
}

fn stream_at(map: vec2<f32>) -> Stream {
    var stream: Stream;
    for (var i = 0u; i < 16u; i += 2u) {
        let span = terrain.currents[i];
        let bed = terrain.currents[i + 1u];
        if bed.z == 0.0 { break; }
        // The signed dimensions from river_currents carry the two special
        // profiles in spare sign bits. Limit the face to the actual outlet.
        let half_width = abs(bed.z);
        let descent = abs(bed.w);
        if map.x < span.x || map.x > span.z || map.y < span.y || map.y > span.w + descent
            || (map.y > span.w && abs(map.x - bed.y) > half_width) {
            continue;
        }
        let row = map.y - span.y;
        let run = span.w - span.y;
        let turn = clamp(row / run, 0.0, 1.0);
        let bend = turn * turn * (3.0 - 2.0 * turn);
        var center = mix(bed.x, bed.y, bend);
        var path = row + abs(bed.y - bed.x) * 0.39 * bend;
        var slope = (bed.y - bed.x) * 6.0 * turn * (1.0 - turn) / run;
        if bed.z < 0.0 {
            let width = 2.0 * half_width;
            // The Baptism swings east, then west. One eased elbow per
            // third of the upper reach leaves a straight run at both ends.
            let t = clamp((vec2<f32>(row) - vec2<f32>(6.7, 14.7)) / 6.6,
                vec2<f32>(0.0), vec2<f32>(1.0));
            let elbow = t * t * (vec2<f32>(3.0) - 2.0 * t);
            let side = t * (vec2<f32>(1.0) - t) * (6.0 * width / 6.6);
            center += width * (elbow.x - elbow.y);
            path += 0.30 * width * (elbow.x + elbow.y);
            slope += side.x - side.y;
        }
        stream.course = vec4<f32>(map.x - center, path, normalize(vec2<f32>(slope, 1.0)));
        stream.half_width = half_width;
        stream.drop_length = descent;
        stream.spillway = bed.w < 0.0;
        stream.from_head = row;
        stream.past_lip = map.y - span.w;
        break;
    }
    return stream;
}

// A short pair of advected fields avoids both accumulating shear and
// snapping back to the same texture. Each reset occurs at zero weight.
fn river_surface(site: vec2<f32>, velocity: vec2<f32>, phase: f32) -> vec3<f32> {
    let scatter = town_grain(site*0.24);
    let t = fract(phase*(8.0/6.2831853) + scatter*0.39);
    let u = fract(t+0.5);
    let q = site * 1.54;
    let near = water_noise_gradient(q - velocity*((t-0.5)*3.6),42.8);
    let far = water_noise_gradient(q - velocity*((u-0.5)*3.6) + vec2<f32>(8.1,3.4),96.3);
    let weight = smoothstep(0.0,1.0,abs(2.0*t-1.0));
    let sample = mix(near,far,weight);
    return vec3<f32>((sample.x-0.5)*1.7,sample.yz);
}

// Submerged decks and static drawings borrow phase from a live tile.
// Recover the bearing on the actual bed. Native UVs need no extra read.
fn local_bearing(map: vec2<f32>, uv: vec2<f32>, donor: f32) -> f32 {
    let cell = map - terrain.water_bounds.xy;
    let size = max(terrain.water_bounds.zw, vec2<f32>(1.0));
    if all(abs(cell - uv * size) < vec2<f32>(0.5)) { return donor; }
    let code = round(textureSampleLevel(water_mask, water_mask_sampler, cell / size, 0.0).r * 255.0);
    if code == 0.0 { return 1.0; }
    return select(code + 127.0, code, code >= 128.0) / 255.0;
}

fn rippled_pool_optics(map: vec2<f32>, stream: Stream, bearing: f32,
    distance: f32, depth_distance: f32,
    phase: f32, pixel: f32, blend: f32,
    deep: vec3<f32>, shallow: vec3<f32>, crest: vec3<f32>,
    style: vec4<f32>, view: vec3<f32>) -> WaterOptics {
    let site = map + terrain.water_chart.xy;
    let p = site * style.x * 1.75;
    let lake = terrain.water_deep.w > 3.5;
    let fen = lake && style.w < 0.31;
    let exposed_lake = lake && style.w > 0.50;
    let boreal = terrain.water_deep.w > 4.5;
    let river = lake && bearing > 0.5 && bearing < 0.999;
    let field = retained_water_optics(map,blend,depth_distance,pixel,distance,river || stream.half_width > 0.0);
    let d0 = vec2<f32>(0.940, 0.342);
    let d1 = vec2<f32>(-0.447, 0.894);
    let d2 = vec2<f32>(0.781, -0.625);
    let d3 = vec2<f32>(0.242, 0.970);
    let a = dot(p, d0) * 0.82 - phase * 2.0;
    let b = dot(p, d1) * 1.37 + phase * 3.0;
    let c = dot(p, d2) * 3.10 - phase * 5.0;
    let d = dot(p, d3) * 6.20 + phase * 7.0;
    let fine = 1.0 - smoothstep(0.3, 1.2, pixel * style.x * 1.75 * 6.20);
    var long0 = vec3<f32>(sin(a),d0*cos(a));
    var long1 = vec3<f32>(sin(b),d1*cos(b));
    var ripple = sin(c);
    var crest_field = sin(c) * 0.65 + sin(b) * 0.35;
    var slope = long0.yz * 0.56 + long1.yz * 0.28
        + (d2 * cos(c) * 0.12 + d3 * cos(d) * 0.04) * fine;
    let spring = stream.half_width > 0.0;
    var threads = 0.0;
    var breaker = 0.0;
    if (river && !spring) || (spring && distance < 0.66 + pixel) {
        // An authored waterfall reach wins over an overlapping river guide.
        let angle = (round(bearing*255.0)-128.0)*(6.2831853/127.0);
        let axis = select(vec2<f32>(cos(angle),sin(angle)),stream.course.zw,spring);
        let wall = 1.0-smoothstep(0.08,2.25,distance);
        let incidence = dot(field.bank,axis);
        let lee = wall*smoothstep(0.35,0.95,incidence);
        let tangent = axis - field.bank*(wall*incidence);
        let curl = vec2<f32>(-field.bank.y,field.bank.x);
        let velocity = tangent*(1.0-lee*0.80)
            + curl*(lee*0.38*sin(phase*3.0+dot(site,vec2<f32>(1.8,1.3))));
        let advected = river_surface(site,velocity,phase);
        let upstream = smoothstep(0.30,0.91,-incidence);
        let lip = 0.30+0.086*advected.x;
        let head = (1.0-smoothstep(0.035,0.27+pixel,abs(distance-lip)))*upstream;
        breaker = head*smoothstep(-0.21,0.64,advected.x)*fine;
        if !spring {
            long0 = vec3<f32>(advected.x,velocity*0.4);
            long1 = vec3<f32>(0.0);
            ripple = advected.x;
            crest_field = ripple*(1.0-lee*0.8);
            let flank = vec2<f32>(-axis.y,axis.x);
            let shear = flank*dot(flank,advected.yz);
            slope = (advected.yz*0.29 + shear*0.33 - velocity*0.17)*(1.0-lee*0.68)
                + field.bank*head*0.66;
            // Highlight narrow streaks with a cross-current gradient.
            // Broad patches of high noise read as reflected clouds.
            let filament = 1.0-smoothstep(0.028,0.15+pixel,abs(advected.x-0.25));
            // Light just the sunward face. Lighting both signs closes
            // the contour around each patch and makes it look like a bubble.
            let alignment = dot(flank,advected.yz) - 0.65*abs(dot(axis,advected.yz));
            let parallel = smoothstep(0.16,0.78,alignment);
            threads = filament*parallel*length(velocity)*fine*0.54;
        }
    }
    if spring {
        let channel = stream.course;
        let flow = channel.zw;
        let lateral = vec2<f32>(flow.y, -flow.x);
        // Narrow ripples follow the bed. Transport the silver as well as
        // the normals, so a downstream camera sees the same direction.
        let along = channel.y;
        let cross = channel.x;
        let run = along * 1.32 - phase * 2.0;
        let fast = along * 2.88 - phase * 5.0;
        let lane = cross + 0.075 * sin(run + cross * 2.1) + 0.036 * cos(fast - cross);
        let drift = mineral_field(vec3<f32>(lane * 2.1, sin(run), cos(run)));
        let light = mineral_field(vec3<f32>(lane * 6.7, sin(fast) * 1.36, cos(fast) * 1.36));
        let wave = run + 0.71 * sin(cross * 3.8) + 1.68 * drift;
        let tip = fast - 2.8 * cross + 1.39 * light;
        long0 = vec3<f32>(sin(wave), flow * cos(wave)) * 0.49;
        long1 = vec3<f32>(sin(tip), flow * cos(tip)) * 0.37;
        ripple = (light - 0.5) * 1.68;
        crest_field = 0.59 * long1.x + ripple * 0.66;
        slope = flow * (0.18 * cos(wave) + 0.11 * cos(tip) - 0.30)
            + lateral * (0.43 * (drift - 0.5) + 0.29 * ripple * fine);
        let broken = smoothstep(0.55, 0.87, 0.64 * light + 0.36 * drift);
        let thread = smoothstep(0.26, 0.88, sin(tip) + 0.35 * sin(wave));
        let central = 1.0 - smoothstep(0.57, 1.33, abs(cross) / stream.half_width);
        threads = (broken * (0.28 + 0.72 * thread) + 0.08 * smoothstep(0.12, 0.37, long1.x))
            * central * smoothstep(0.0, 1.7, stream.from_head) * fine;
    } else if !river && style.w > 0.25 {
        // All outdoor ponds and seas share stochastic crossing wavelets.
        // Sampling global map coordinates keeps cropped region seams stable.
        // Independent seeds avoid the regular rows of a sinusoidal envelope.
        let footprint = pixel*style.x*1.75;
        long0 = coastal_wave_packet(p,d0,0.82,0.63,-phase*2.0,phase,11.7,footprint);
        long1 = coastal_wave_packet(p,d1,1.37,0.91,phase*3.0,-phase*2.0,29.3,footprint);
        // Short crossing waves carry the reflection. Give the two lake
        // groups comparable weights so neither dominates the highlights.
        if lake {
            // Long Superior group, open inland chop, short muted fen
            // facets. Shelter increases toward the actual bank and reeds.
            let fetch = smoothstep(0.12,4.6,depth_distance);
            var chop = vec3<f32>(0.0);
            if fine > 0.0 {
                chop = lake_wavelet(p,d2,3.65,-phase*5.0,47.1,footprint);
                if !fen && !boreal && footprint*6.20 < 1.05 {
                    chop += lake_wavelet(p,d3,6.20,phase*7.0,83.9,footprint);
                }
            }
            // Break the broad reflection into crossing swells. A single
            // dominant slope stripes the sky color across exposed water.
            let broad = select(0.17,0.33,exposed_lake);
            let crossing = select(0.14,0.23,exposed_lake);
            let chop_gain = select(0.37,0.24,exposed_lake);
            slope = (long0.yz*broad + long1.yz*crossing + chop.yz*chop_gain)
                * mix(select(0.34,0.68,exposed_lake),1.0,fetch);
            ripple = chop.x*0.55;
            // Superior's main swell tilts the sky across a broad front.
            // Only short runs where a crossing packet reinforces it break
            // into bright facets. A lone carrier draws long parallel bars.
            let shoulder = long0.x*0.48 + long1.x*0.34 + ripple*0.69;
            crest_field = select(ripple,shoulder,exposed_lake);
        } else {
            let chop0 = coastal_wave_packet(p,d2,3.10,2.30,-phase*5.0,-phase*3.0,47.1,footprint);
            let chop1 = coastal_wave_packet(p,d3,6.20,4.10,phase*7.0,phase*2.0,83.9,footprint);
            slope = long0.yz * 0.18 + long1.yz * 0.13
                + chop0.yz * 0.42 + chop1.yz * 0.27;
            crest_field = chop0.x * 0.65 + chop1.x * 0.35;
            ripple = chop0.x;
        }
    }
    // Capillary motion damps at the actual shore rather than clipping through
    // piers and rocks. The same retained distance field gives islands shallows.
    let strength = style.y * mix(0.35, 1.4, smoothstep(0.0, 1.2, distance));
    let bank_damping = smoothstep(0.04,0.6,distance);
    let weather=water_cloud_cover();
    let rain=rain_ripple(site,phase,pixel);
    // Resolve the blade's wet edge immediately between sparse source steps.
    // No trailing coordinates or time functions are attached to the hull.
    var blade = 0.0;
    var blade_slope = vec2<f32>(0.0);
    let delta = map-terrain.water_contact.xy;
    if lake && terrain.water_contact.w < -0.5 && dot(delta,delta) < 0.55 {
        let heading = -5.0-terrain.water_contact.w;
        let back = vec2<f32>(cos(heading),sin(heading));
        let along = dot(delta,back);
        let cross = dot(delta,vec2<f32>(-back.y,back.x));
        let lip = along-0.125+cross*cross*1.28;
        let load = smoothstep(0.0,0.090,terrain.water_contact.z)*bank_damping;
        blade = load*(1.0-smoothstep(0.021,0.14+pixel,abs(lip)))
            *(1.0-smoothstep(0.15,0.43,abs(cross)));
        blade_slope = back*(blade*0.26);
    }
    let combined_slope = slope*strength*(1.0+weather*0.28) + blade_slope
        + field.slope*bank_damping*select(1.0,2.15,lake) + rain.xy*bank_damping*0.115;
    let normal = normalize(vec3<f32>(-combined_slope.x, 1.0, -combined_slope.y));
    let facing = clamp(dot(normal, view), 0.0, 1.0);
    let fresnel = 0.02 + 0.98 * pow(1.0 - facing, 5.0);
    let swell = long0.x * 0.55 + long1.x * 0.30 + ripple * 0.15 * fine;
    let refracted = refract(-view,normal,1.0/1.333);
    let optical_path = select(depth_distance,depth_distance/max(-refracted.y,0.25),style.w > 0.25);
    let shallows = exp(-optical_path * 0.72);
    var color = mix(deep, shallow, shallows * 0.85);
    color *= 0.94 + swell * 0.14;
    // Short broken silver crests leave broad quiet areas between wavelets.
    // Periodic drift stays continuous when the retained motion wraps at TAU.
    let breakup = town_grain(p * 0.72 + vec2<f32>(sin(phase), cos(phase)) * 0.22);
    let silver_crests = lake && terrain.water_motion.w >= 0.0 && !boreal && !fen && !spring && !river;
    let ridge = smoothstep(select(0.72, 0.26, silver_crests), select(0.97, 0.65, silver_crests), crest_field);
    var glint = ridge * smoothstep(0.38, 0.75, breakup) * fine;
    let rock_contact = smoothstep(0.05, 0.75, depth_distance - distance);
    var lake_focus = 0.0;
    if lake {
        let shelf = lake_shelf(site, optical_path, refracted, swell, ripple, pixel);
        lake_focus = shelf.w * bank_damping;
        // Wet shadow at the actual bank, then a thin line of surf on the
        // lake side. The incoming swell pushes the line up the shoal.
        let lip = mix(0.24, 0.11, rock_contact);
        let lap = lip + (breakup - 0.5) * 0.19 - swell * lip * 0.59;
        let feather = clamp(pixel * 1.3, 0.065, 0.24);
        let lace = 1.0 - smoothstep(0.025, feather + 0.065, abs(distance - lap));
        let windbreak = town_grain(p * 1.91 + vec2<f32>(sin(phase), cos(phase))*0.17);
        let impact = smoothstep(0.04,0.59,long0.x+long1.x*0.35);
        let face = smoothstep(-0.18,0.82,-dot(field.bank,d0));
        let exposure = select(0.21,face*1.55,exposed_lake);
        let wash = lace * smoothstep(0.37, 0.78, breakup*0.53 + windbreak*0.47 + ripple * 0.12)
            * impact * exposure * (1.0 - rock_contact * 0.79);
        color = shelf.rgb * mix(0.49, 1.0, smoothstep(0.0, lip, distance));
        // Trace the reflected view toward the nearby bank. The two distance
        // channels distinguish a solid shore from narrow rocks and pilings.
        // The submerged foot is dark. A steeper facet sees the lighter
        // timber or dry rock above it, lit by the current scene palette.
        var reflected_edge = 0.0;
        if distance < 3.5 {
            let ray = reflect(-view, normal);
            let reach = clamp((1.19 + ripple * 0.42) / max(ray.y, 0.18), 0.4, 3.5);
            let hit = shore_distances(map + ray.xz * reach);
            let cover = (1.0 - smoothstep(0.04, 0.38 + pixel, hit.x))
                * (1.0 - smoothstep(0.12, 3.5, distance));
            let vertical = smoothstep(0.10, 0.84, hit.y - hit.x);
            let height = distance * max(ray.y, 0.0) / max(length(ray.xz), 0.18);
            let dry = smoothstep(0.23, 1.17, height + 0.21 * ripple);
            let upright = mix(vec3<f32>(0.063, 0.040, 0.035),
                vec3<f32>(0.23, 0.114, 0.059), dry);
            let reflected_bank = mix(vec3<f32>(0.061, 0.089, 0.075), upright, vertical);
            reflected_edge = cover * (0.52 + vertical * 0.48);
            let weight = clamp(0.46 + ripple * 0.29 + fresnel * 0.47 + 0.18 * vertical, 0.0, 0.84);
            color = mix(color, reflected_bank * crest, cover * weight);
        }
        if boreal && distance < 7.7 && pixel < 0.22 {
            // Trace two longer rays into the real bank mask. The higher
            // canopy shelters the edge of the island. A dry pier on its
            // own is too narrow to produce a stripe of forest.
            let ray = reflect(-view, normal);
            let reach = min(9.8, 4.45 / max(ray.y, 0.16));
            let spot = map + ray.xz * reach;
            let woods = shore_distances(spot).y;
            let middle = shore_distances(mix(map, spot, 0.53)).y;
            let fringe = smoothstep(0.04, 0.46 + pixel, min(woods, middle));
            let trees = (1.0 - fringe) * (1.0 - smoothstep(2.8, 7.7, distance));
            let shadow = vec3<f32>(0.019, 0.058, 0.047) * (0.77 + 0.46 * breakup);
            color = mix(color, shadow * crest, trees * (0.32 + 0.43 * fresnel));
            reflected_edge = max(reflected_edge, trees * 0.89);
        }
        color = mix(color, crest, wash * style.z * 0.68);
        // Fine crossing ripples split the silver into short illuminated
        // facets. Filter them out well before the horizon to avoid shimmer.
        var flecks = 0.0;
        if fine > 0.0 && !river && !spring {
            flecks = smoothstep(0.42, 0.72, town_grain(p * vec2<f32>(4.6, 9.0)
                + vec2<f32>(ripple, swell) * 0.64));
        }
        let silver = select(select(0.12, 0.095 + style.y * 0.65, silver_crests), 0.045, boreal || fen);
        let fringe_light = smoothstep(0.13, 0.42, crest_field) * fine * flecks
            * select(1.0,smoothstep(0.18,0.67,breakup),exposed_lake);
        // A facet reflecting a wall cannot also carry a bright sky fleck.
        // Keep the small breaking wave at the contact independent of this.
        let sky_fraction = 1.0 - 0.86 * reflected_edge;
        glint *= sky_fraction * select(1.0,0.27,river || spring);
        color = mix(color, crest, bank_damping * silver *
            (glint * (0.35 + flecks) + fringe_light * 0.79 * sky_fraction));
    } else {
        color = mix(color, crest, glint * style.y * 0.60);
        // Refracted light makes a soft moving network in the shallow margin.
        // It disappears into blue absorption offshore instead of covering the
        // whole sea with a repeated bright pattern.
        let caustic_field = sin(c + sin(a)) + sin(b + sin(c));
        var caustic = pow(1.0 - min(abs(caustic_field), 1.0), 5.0) * fine;
        if style.w > 0.25 && style.w < 0.39 {
            // A narrow outdoor pond must not magnify two continuous carriers
            // into silver ribbons. Rotated, gently warped contours form a soft
            // broken light network; indoor pools retain their existing caustics.
            let q=vec2<f32>(p.x*0.82-p.y*0.57,p.x*0.57+p.y*0.82)*2.4
                +vec2<f32>(sin(phase),cos(phase))*0.24
                +vec2<f32>(breakup-0.5,long0.x)*0.24;
            let contour=abs(town_grain(q)-0.5)*5.0;
            caustic=pow(1.0-min(contour,1.0),6.0)*fine*0.35;
        }
        // Open coastal water has no authored visible bed to receive pool-floor
        // caustics. Pools and sheltered water retain their existing treatment.
        color += shallow * caustic * shallows * select(0.24, 0.0,
            style.w > 0.39 || terrain.water_motion.z > 0.0);
        // One feathered, broken wash follows banks; no repeated contour bands or
        // foam at the unknown edge of a streamed region. Live phase drives its lap.
        // A small sea-rock foot carries a thin broken wash, not the broad bright
        // beach margin of a real bank. Dense native rows must not merge into a
        // lattice of pale square islands beneath the unchanged rocks.
        let wash_width = mix(0.16, 0.06, rock_contact)
            + mix(0.10, 0.03, rock_contact) * sin(phase * 2.0 + breakup * 5.0);
        let lacing = town_grain(p*2.7 + vec2<f32>(long0.x,long1.x)*0.24);
        let wash = (1.0 - smoothstep(wash_width*0.72, wash_width + mix(0.16, 0.08, rock_contact), distance))
            * smoothstep(0.38, 0.81, breakup*0.57+lacing*0.43);
        color = mix(color, crest, wash * style.z * 0.42 * mix(1.0, 0.45, rock_contact));
        if style.w > 0.25 && distance < 1.4 {
            // Reflection of the actual opaque edge reduces the painted white
            // ribbon along quays and small ponds. No new screen capture or
            // off-map geometry; unknown streamed edge stays unobstructed.
            let ray=reflect(-view,normal);
            let reach=clamp(0.52/max(ray.y,0.25),0.45,1.8);
            let bank=shore_distances(map+ray.xz*reach);
            let occlusion=(1.0-smoothstep(0.05,0.35+pixel,bank.x))
                *(1.0-smoothstep(0.05,1.4,distance));
            color*=1.0-occlusion*(0.22+fresnel*0.14);
        }
    }
    // The incoming swell spreads against the fitted rock foot, then thins
    // around its shoulders. Use the contact gradient rather than a circular
    // decal: adjacent rocks retain their own outlines and quiet lee sides.
    var rock_foam = 0.0;
    var reflected_slope = vec2<f32>(0.0);
    if style.w > 0.39 && rock_contact > 0.0 && distance < 0.85 {
        let outward = field.bank;
        let exposed = smoothstep(-0.45, 0.65, -dot(outward, d0));
        let arrival = smoothstep(-0.40, 0.72, long0.x + long1.x * 0.30);
        let spread = mix(0.10, 0.42, arrival) * mix(0.65, 1.0, exposed);
        let feather = max(0.07, pixel * 1.5);
        let sheet = 1.0 - smoothstep(spread, spread + feather, distance);
        let lace = town_grain(p * 6.0 + outward * 0.30
            + vec2<f32>(sin(phase * 2.0), cos(phase * 2.0)) * 0.30);
        let broken = smoothstep(0.23, 0.66, lace + arrival * 0.14);
        rock_foam = sheet * broken * mix(0.30, 1.0, exposed)
            * arrival * rock_contact;
        // A single short, breaking face replaces the incident normal only
        // near the contact; it never displaces the level swimming surface.
        reflected_slope = outward * (arrival - 0.35) * sheet * exposed * 0.12;
        color = mix(color, crest, rock_foam * min(style.z * select(1.7, 0.75, lake), 0.88));
    }
    color = mix(color,crest,rain.z*bank_damping*0.19);
    if spring || river {
        color = mix(color, crest, (threads*0.38+breaker*0.64)*bank_damping);
    }
    var result: WaterOptics;
    if lake {
        // Both faces share the same retained slopes that tilt the sky.
        // Preserve a narrow dark trough in overcast and in the reed shadow.
        let facet = dot(field.slope,vec2<f32>(0.42,-0.91));
        let rise = smoothstep(0.0015,0.028,field.crest+facet*0.39);
        let trough = smoothstep(0.0015,0.023,-field.crest-facet*0.33);
        result.contact = vec2<f32>(rise - trough, blade) * bank_damping;
        color *= 1.0-trough*bank_damping*0.46;
        let silver = rise*(0.14+breakup*0.27+smoothstep(-0.22,0.25,ripple)*0.18)*bank_damping;
        color = mix(color,crest,clamp(silver+blade*0.84,0.0,0.88));
    }
    result.color = color;
    result.normal = normalize(normal + vec3<f32>(reflected_slope.x, 0.0, reflected_slope.y));
    result.fresnel = (0.02 + 0.98 * pow(1.0 - clamp(dot(result.normal, view), 0.0, 1.0), 5.0))
        * (1.0 - rock_foam * 0.75);
    result.glint = glint;
    result.caustic = field.focus*shallows*bank_damping*0.30 + lake_focus;
    return result;
}

// Scroll a full strip of filaments per source loop. Wrap both lattice
// rows before interpolation so the last row flows into the first. Each
// sample still costs four hashes, as for the stationary bank grain.
fn falling_sheet(x: f32, along: f32, phase: f32) -> f32 {
    let p = vec2<f32>(x, 28.0 * fract(along / 28.0 - phase / 6.2831853));
    let cell = floor(p);
    let next = select(cell.y + 1.0, 0.0, cell.y >= 27.0);
    let t = fract(p);
    let f = t * t * (vec2<f32>(3.0) - 2.0 * t);
    let top = mix(mineral_hash(vec3<f32>(cell, 17.0)),
        mineral_hash(vec3<f32>(cell.x + 1.0, cell.y, 17.0)), f.x);
    let bottom = mix(mineral_hash(vec3<f32>(cell.x, next, 17.0)),
        mineral_hash(vec3<f32>(cell.x + 1.0, next, 17.0)), f.x);
    return mix(top, bottom, f.y);
}

// Aerated water takes the phase of the native stream. Map distance plus
// lost height lets a curl travel down the face without stretching into a
// blurred patch. Integer phase rates close cleanly at the source loop.
fn river_froth(map: vec2<f32>, height: f32, phase: f32, pixel: f32,
    impact: f32, pool: f32, reach: Stream, contact: vec2<f32>) -> vec3<f32> {
    // The same signed wake that tilts the reflection parts the sheet and
    // folds foam back over its crest, even below a fully aerated drop.
    let pressure = contact.x + 0.72 * contact.y;
    // Shorten the travel time per cell toward the toe. Both ends meet
    // the unwarped water at the same phase, even on a stepped cascade.
    let t = clamp(reach.past_lip / max(reach.drop_length, 1.0), 0.0, 1.0);
    let travel = reach.drop_length * 0.56 * t * (1.0 - t);
    let s = map.y - height * 0.63 + travel - pressure * 0.18;
    let eddy = town_grain(vec2<f32>(map.x * 0.82, s * 0.49)
        + vec2<f32>(cos(phase), sin(phase)) * 0.19);
    let curl = sin(s * 2.8 + eddy * 6.8 - phase * 5.0);
    let sway = select(0.56, mix(0.21, 0.56, pool), reach.spillway);
    let x = map.x + (eddy - 0.5) * sway + curl * (0.023 + pool * 0.09) + 0.11 * pressure;
    // Broad channels split into faster, thinner ribbons on the way down.
    let fold = town_grain(vec2<f32>(x * 2.25, s * 0.43));
    let run = s * 2.35 - phase * 7.0 + fold * 4.3;
    let fine = 1.0 - smoothstep(0.062, 0.204, pixel);
    var stream = 0.5;
    if fine > 0.0 {
        stream = mix(0.5, falling_sheet(x * 5.83, s * 0.84 + 0.43 * fold, phase), fine);
    }
    let surge = sin(run + 4.2 * stream + eddy * 3.0);
    let drift = sin(s * 5.1 - phase * 13.0 + 3.1 * fold + curl);
    let bead = smoothstep(0.44, 0.82, stream + 0.22 * surge);
    let front = smoothstep(0.27, 0.91, surge * 0.70 + drift * 0.39);
    // The crest outlines only catch light in patches as the faster
    // filaments overtake a breaking wave.
    let thread = sin(x * 29.8 + fold * 5.6 + stream * 2.4 + 0.36 * drift);
    let gleam = smoothstep(0.66, 0.97, thread) * fine * (0.51 + 0.49 * front);

    // The last few cells churn into round overlapping white caps. Their
    // lee sides open into the receiving water at irregular intervals.
    var lace = 0.48;
    if pool > 0.0 && fine > 0.0 {
        let p = vec2<f32>(x * 3.28 - s * 1.46, x * 1.94 + s * 2.71);
        lace = foam_clusters(p + vec2<f32>(surge * 0.23, curl * 0.27));
    }
    let rim = smoothstep(0.28, 0.53, lace) * (1.0 - smoothstep(0.61, 0.85, lace));
    let tuft = mix(0.48, lace, fine);
    // Long translucent strands on the descent. Reserve the round
    // bubbles for the rebound at the foot of the fall.
    let veil = smoothstep(0.28, 0.78, fold * 0.54 + stream * 0.46 + 0.079 * surge);
    var sheet = impact;
    var foam = 0.08 + veil * 0.44 + front * 0.059 + bead * 0.23
        + gleam * (0.15 + bead * 0.19);
    if reach.spillway {
        // A shallow horseshoe of clear water folds over the mill apron.
        // The broad sheet tears into narrow threads before hitting bottom.
        let across = clamp(reach.course.x / reach.half_width, -1.0, 1.0);
        let lip = (0.045 + 0.21 * across * across) * reach.drop_length;
        let below = reach.past_lip - lip + 0.07 * curl - pressure * 0.16;
        // Leave the water upstream of the arc glossy. Only the tops of
        // moving folds catch the light as they tip over the edge.
        sheet *= smoothstep(-0.53, 0.08, below);
        let roll = smoothstep(0.18, 0.80, 0.48 * fold + 0.41 * bead + 0.27 * front);
        let glint = 1.0 - smoothstep(0.015, 0.10 + 0.16 * roll + pixel, abs(below));
        let air = smoothstep(0.14, 3.44, below + 0.93 * (stream - 0.5) + 0.29 * surge);
        let ribs = smoothstep(0.31, 0.83, stream + 0.21 * drift);
        foam = glint * (0.12 + 0.76 * roll) + 0.026 + air * (0.09 + 0.31 * veil
            + 0.31 * ribs + 0.12 * front + gleam * (0.06 + 0.23 * bead));
    }
    let crest = smoothstep(0.24, 0.81, tuft + 0.25 * surge + 0.17 * bead);
    let boil = 0.26 + crest * 0.53 + rim * fine * 0.18 + bead * 0.10;
    let cover = smoothstep(0.0, 1.0, sheet * (0.82 + 0.37 * eddy)
        + (tuft - 0.5) * 0.31 * sheet);
    let froth = clamp(mix(foam, boil, pool) + pressure * 0.39 + contact.y * 0.37, 0.0, 1.0);
    return vec3<f32>(cover, froth, stream);
}

// Original Northstar interior floor pigments: use physical source pixel
// coordinates but continuous analytic inlay and filtered grain. There is
// no nearest-neighbor sample of the handheld floor artwork.
fn ns_hand(p:vec2<f32>,axis:vec2<f32>,reach:f32,width:f32,aa:f32)->f32 {
    let d=dot(p,axis);
    let side=abs(dot(p,vec2<f32>(axis.y,-axis.x)));
    let half_width=width*(1.0-clamp(d/reach,0.0,1.0)*0.42);
    let edge=max(max(-2.33-d,d-reach),side-half_width);
    return 1.0-smoothstep(-aa,aa,edge);
}
fn ns_mask(v:f32,edge:f32,aa:f32)->f32 {
    return 1.0-smoothstep(edge-aa,edge+aa,v);
}
fn ns_band(v:f32,edge:f32,width:f32,aa:f32)->f32 {
    return ns_mask(abs(v-edge),width,aa);
}
fn ns_ellipse(p:vec2<f32>,r:vec2<f32>)->f32 {return length(p/r);}
fn ns_stone(p:vec2<f32>,aa:f32)->vec3<f32> {
    let cloud=mineral_field(vec3<f32>(p*0.045,5.1));
    let shale=mineral_field(vec3<f32>(p*0.16,11.0));
    let speckle=mineral_field(vec3<f32>(p*2.3,4.0));
    let resolved=1.0-smoothstep(0.4,1.4,aa);
    let vein=ns_band(sin(p.x*0.046+p.y*0.025+cloud*3.2),0.,0.07,max(0.015,aa*0.055));
    let q=vec2<f32>(p.x+floor(p.y/16.0)*8.0,p.y);
    let seam=min(abs(fract(q.x/24.0+0.5)-0.5)*24.0,abs(fract(q.y/16.0+0.5)-0.5)*16.0);
    let joint=ns_mask(seam,0.21,aa);
    // Cream glazed limestone with a honey undertone, as painted on the
    // original Link Club service floor. Broad glaze and warm grout remain
    // visible under the blue booth shadows, instead of featureless gray.
    let base=vec3<f32>(0.79,0.70,0.50)*(0.91+cloud*0.15+(shale-0.5)*0.045+(speckle-0.5)*0.06*resolved);
    let glaze=ns_band(seam,0.59,0.11,aa)*0.12;
    return mix(base+vec3<f32>(0.026,0.018,0.007)*(vein+glaze),vec3<f32>(0.56,0.44,0.29),joint*0.58);
}
fn ns_wood(p0:vec2<f32>,kind:f32,aa:f32)->vec3<f32> {
    var p=p0;
    if kind==1.0 {
        let group=vec2<f32>(floor(p0.x/12.0),floor(p0.y/12.0));
        if fract((group.x+group.y)*0.5)>0.1 {p=p0.yx;}
    }
    let row=floor(p.y/4.8);
    let length=32.0+mineral_hash(vec3<f32>(row,12.0,8.0))*13.0;
    let shifted=p.x+mineral_hash(vec3<f32>(row,6.0,4.0))*31.0;
    let piece=vec2<f32>(floor(shifted/length),row);
    let panel=mineral_hash(vec3<f32>(piece,11.0));
    let wide=mineral_field(vec3<f32>(p.x*0.035,p.y*0.4,7.0));
    let fine=mineral_field(vec3<f32>(p.x*0.13,p.y*3.4,4.0));
    let grain=0.5+0.5*sin(p.y*3.7+wide*2.2+p.x*0.055);
    let resolved=1.0-smoothstep(0.22,0.85,aa);
    let seam=min(abs(fract(shifted/length+0.5)-0.5)*length,abs(fract(p.y/4.8+0.5)-0.5)*4.8);
    let join=ns_mask(seam,0.10,aa);
    let oak=select(select(vec3<f32>(0.28,0.145,0.075),vec3<f32>(0.25,0.145,0.085),kind==1.0),vec3<f32>(0.20,0.15,0.115),kind==2.0);
    let pigment=0.80+panel*0.24+wide*0.10+(fine-0.5)*0.080*resolved-pow(grain,6.0)*0.09*resolved;
    return mix(oak*pigment,oak*0.44,join*0.68);
}
fn ns_weave(p:vec2<f32>,aa:f32)->f32 {
    let fine=1.0-smoothstep(0.18,0.95,aa);
    let coarse=1.0-smoothstep(0.5,1.65,aa);
    let warp=sin(p.x*5.2)*sin(p.y*5.2);
    let twill=sin((p.x+p.y)*1.8)*sin((p.x-p.y)*1.8);
    return 1.0+warp*0.055*fine+twill*0.055*coarse;
}
fn ns_runner(p:vec2<f32>,kind:f32,aa:f32)->vec3<f32> {
    var u=p.x-160.0;
    var v=p.y;
    var width=64.0;
    if kind==4.0 {u=p.y-64.0;v=p.x;width=32.0;}
    let edge=min(u,width-u);
    let body=vec3<f32>(0.23,0.047,0.064);
    let border=vec3<f32>(0.39,0.21,0.10);
    let warm=vec3<f32>(0.53,0.36,0.16);
    let center=abs(u-width*0.5);
    let along=abs(fract(v/32.0+0.5)-0.5)*32.0;
    let diamond=center/(width*0.29)+along/11.0;
    let ornament=ns_band(diamond,1.0,0.065,max(0.01,aa*0.11));
    let petal=ns_band(center/(width*0.17)+along/6.0,1.0,0.075,max(0.01,aa*0.13));
    let inner=ns_mask(center,1.0,aa)*ns_mask(along,1.2,aa);
    var col=mix(body,border,ornament*0.60+petal*0.38+inner*0.43);
    col=mix(col,vec3<f32>(0.085,0.033,0.035),ns_mask(edge,1.45,aa));
    col=mix(col,warm,ns_band(edge,2.4,0.38,aa)*0.85+ns_band(edge,4.8,0.34,aa)*0.74);
    return col*ns_weave(p,aa);
}
fn ns_compass(p:vec2<f32>,center:vec2<f32>,r:vec2<f32>,aa:f32,stone:vec3<f32>)->vec3<f32> {
    let q=p-center;
    let v=ns_ellipse(q,r);
    let a=max(0.006,aa/min(r.x,r.y));
    let navy=vec3<f32>(0.035,0.085,0.15);
    let gold=vec3<f32>(0.59,0.405,0.16);
    let dark=vec3<f32>(0.17,0.15,0.115);
    var result=mix(stone,dark,ns_mask(v,1.0,a));
    result=mix(result,gold,ns_mask(v,0.925,a));
    result=mix(result,navy,ns_mask(v,0.86,a));
    result=mix(result,gold,ns_band(v,0.75,0.018,a));
    let axy=abs(q);
    let cross=max(ns_mask(axy.x,0.73,aa)*ns_mask(axy.y,r.y*0.59,aa),ns_mask(axy.y,0.73,aa)*ns_mask(axy.x,r.x*0.58,aa));
    let point=axy.x/(r.x*0.55)+axy.y/(r.y*0.55);
    let arms=ns_mask(point,1.0,a)*ns_mask(min(axy.x,axy.y),1.9,aa);
    let diag=ns_mask(abs(axy.x-axy.y*r.x/r.y),0.58,aa)*ns_mask(point,0.75,a);
    result=mix(result,gold,max(max(cross,arms),diag));
    return mix(result,vec3<f32>(0.81,0.72,0.46),ns_mask(length(q),2.0,aa));
}
// Exact joined floor graphics authored in
// place_pixels/legends/works/headquarters.rs::operations. Coordinates are
// native room pixels, never viewport-relative. Only 57/68 floor source
// phases can sample this material, so labels, stairs, shutters and pads
// still use the original composited atlas.
fn ns_ops_box(p:vec2<f32>,origin:vec2<f32>,extent:vec2<f32>,aa:f32)->f32 {
    let d=abs(p-origin-extent*0.5)-extent*0.5;
    return 1.0-smoothstep(-aa,aa,max(d.x,d.y));
}
fn ns_operations_markings(p:vec2<f32>,aa:f32,base:vec3<f32>)->vec3<f32> {
    var c=base;
    let lane=array<vec4<f32>,7>(vec4<f32>(4.,16.,3.,4.),vec4<f32>(9.,10.,4.,10.),
        vec4<f32>(2.,14.,7.,2.),vec4<f32>(13.,14.,9.,2.),vec4<f32>(22.,16.,7.,4.),
        vec4<f32>(19.,3.,4.,4.),vec4<f32>(4.,3.,4.,4.));
    for(var i=0u;i<7u;i=i+1u){
        let v=lane[i]*16.;
        let mask=ns_ops_box(p,v.xy,v.zw,aa);
        if mask<=0.0 {continue;}
        let q=p-v.xy;
        let e=min(min(q.x,v.z-q.x),min(q.y,v.w-q.y));
        c=mix(c,base*vec3<f32>(.89,.94,1.04),mask*.80);
        c=mix(c,vec3<f32>(.16,.23,.29),ns_mask(e,1.0,aa)*mask*.9);
        c=mix(c,vec3<f32>(.43,.54,.59),ns_band(e,1.50,.23,aa)*mask*.85);
    }
    // Original two interrupted boundary lines. Their gaps are the
    // actual card doors and machine faces, not arbitrary new crossing gates.
    let dash_x=36.+floor((p.x-36.)/16.)*16.;
    if dash_x>=36. && dash_x<350. && !(dash_x>=142. && dash_x<208.) && !(dash_x>=256. && dash_x<288.){
        let dash=max(ns_ops_box(p,vec2<f32>(dash_x,227.),vec2<f32>(9.,2.),aa),
                    ns_ops_box(p,vec2<f32>(dash_x,251.),vec2<f32>(9.,2.),aa));
        c=mix(c,vec3<f32>(.68,.78,.78),dash*.92);
    }
    let rail=array<vec4<f32>,5>(vec4<f32>(48.,32.,96.,1.),vec4<f32>(156.,32.,96.,1.),
        vec4<f32>(397.,160.,32.,1.),vec4<f32>(416.,124.,64.,0.),vec4<f32>(288.,201.,64.,0.));
    for(var i=0u;i<5u;i=i+1u){
        let v=rail[i];let q=p-v.xy;
        let along=select(q.x,q.y,v.w>0.5);let cross=select(q.y,q.x,v.w>0.5);
        let mask=ns_ops_box(vec2<f32>(along,cross),vec2<f32>(0.),vec2<f32>(v.z,7.),aa);
        if mask<=0.0 {continue;}
        let e=min(cross,7.-cross);
        var track=mix(vec3<f32>(.13,.20,.26),vec3<f32>(.45,.55,.59),ns_band(e,.45,.27,aa));
        let wire=select(vec3<f32>(.35,.75,.81),vec3<f32>(.77,.23,.16),i==0u);
        track=mix(track,wire,ns_band(cross,3.2,.62,aa)*.94);
        let b=fract((along-5.)/16.)*16.;
        let cover=ns_ops_box(vec2<f32>(b,cross),vec2<f32>(0.,1.),vec2<f32>(5.,5.),aa);
        track=mix(track,vec3<f32>(.40,.47,.51),cover*.94);
        c=mix(c,track,mask);
    }
    let drain=array<vec3<f32>,7>(vec3<f32>(80.,109.,56.),vec3<f32>(158.,180.,36.),
        vec3<f32>(158.,291.,36.),vec3<f32>(52.,327.,72.),vec3<f32>(371.,326.,72.),
        vec3<f32>(307.,135.,52.),vec3<f32>(429.,213.,40.));
    for(var i=0u;i<7u;i=i+1u){
        let v=drain[i];let q=p-v.xy;let ext=vec2<f32>(v.z,11.);
        let mask=ns_ops_box(q,vec2<f32>(0.),ext,aa);
        if mask<=0.0 {continue;}
        let edge=min(min(q.x,v.z-q.x),min(q.y,11.-q.y));
        var grate=mix(vec3<f32>(.25,.35,.40),vec3<f32>(.54,.65,.67),ns_band(edge,.55,.3,aa));
        let sx=fract((q.x-3.)/4.)*4.;
        let slot=ns_ops_box(vec2<f32>(sx,q.y),vec2<f32>(.25,2.),vec2<f32>(1.5,6.),aa)
            *ns_ops_box(q,vec2<f32>(3.,2.),vec2<f32>(v.z-6.,6.),aa);
        grate=mix(grate,vec3<f32>(.055,.09,.115),slot*.94);
        c=mix(c,grate,mask);
    }
    // Existing TV bay corner brackets retain their four exact positions.
    for(var x=0u;x<2u;x=x+1u){for(var y=0u;y<2u;y=y+1u){
        let origin=vec2<f32>(342.+f32(x)*72.,183.+f32(y)*70.);
        let q=p-origin;
        let flip=vec2<f32>(select(q.x,10.-q.x,x==1u),select(q.y,10.-q.y,y==1u));
        let bracket=max(ns_ops_box(flip,vec2<f32>(0.),vec2<f32>(10.,1.6),aa),
            ns_ops_box(flip,vec2<f32>(0.),vec2<f32>(1.6,10.),aa));
        c=mix(c,vec3<f32>(.61,.72,.73),bracket*.92);
    }}
    return c;
}
fn ns_industrial_floor(p:vec2<f32>,kind:f32,aa:f32)->vec3<f32> {
    // Native operations block: 32px welded panel, fine recessed seam and
    // four real flush fasteners. World-stable granular brushed steel.
    let grain=town_grain(p*2.1)*(1.0-smoothstep(0.3,2.0,aa));
    let cloud=town_grain(p*0.055);
    let panel=floor(p/16.0);
    let local=p-panel*16.0;
    let edge=min(min(local.x,16.-local.x),min(local.y,16.-local.y));
    var steel=vec3<f32>(0.34,0.43,0.47)*(0.93+cloud*0.12+(grain-0.5)*0.06);
    steel=mix(steel,vec3<f32>(0.13,0.20,0.24),ns_mask(edge,0.32,aa)*0.95);
    steel=mix(steel,vec3<f32>(0.49,0.57,0.60),ns_band(edge,0.72,0.17,aa)*0.48);
    let nearest=abs(local-vec2<f32>(8.0));
    let bolt=length(nearest-vec2<f32>(6.15,6.15));
    steel=mix(steel,vec3<f32>(0.17,0.25,0.28),ns_mask(bolt,.60,aa)*0.88);
    steel=mix(steel,vec3<f32>(0.55,0.62,0.64),ns_band(bolt,.49,.09,aa)*0.6);
    // The exact 68 native tread occupies the lower quarter of its
    // original 32px drawing (rows 20..30), not a new obstacle.
    let q=p-floor(p/32.)*32.;
    if kind==16.0 {
        let r=abs(q-vec2<f32>(16.,25.));
        let outer=max(r.x/16.,r.y/5.5);
        let mask=ns_mask(outer,1.,max(.025,aa/5.5));
        var grate=mix(steel,vec3<f32>(0.17,0.24,0.27),ns_mask(outer,0.90,max(.025,aa/5.5)));
        let bar=abs(fract((q.x+0.5)/4.0)-0.5)*4.0;
        let slot=ns_mask(bar,0.58,aa)*ns_mask(r.y,3.6,aa)*ns_mask(r.x,15.3,aa);
        grate=mix(grate,vec3<f32>(0.055,0.092,0.11),slot*.88);
        grate=mix(grate,vec3<f32>(0.45,0.54,0.56),ns_band(outer,.94,.028,max(.015,aa/5.5)));
        steel=mix(steel,grate,mask);
    }
    if kind==17.0 {return steel;} // unmarked blocked furnishing underlay
    return ns_operations_markings(p,aa,steel);
}
// Jo's installed native home: fine walnut parquet, a woven dispatch
// household rug and the original two directional threshold arrows.
fn ns_dispatcher_floor(p:vec2<f32>,kind:f32,aa:f32)->vec3<f32> {
    let q=p*0.70710678;
    let parquet=vec2<f32>(q.x+q.y,q.y-q.x);
    let group=floor(parquet/11.0);
    let wood_p=select(parquet,parquet.yx,fract((group.x+group.y)*0.5)>0.1);
    let timber=ns_wood(wood_p,0.0,aa)*vec3<f32>(0.81,0.92,1.07);
    if kind==18.0 { return timber; }
    let lo=select(vec2<f32>(48.,48.),vec2<f32>(80.,112.),kind==20.0);
    let extent=select(vec2<f32>(64.,32.),vec2<f32>(32.,16.),kind==20.0);
    let local=p-lo;
    let nearest=min(local,extent-local);
    let edge=min(nearest.x,nearest.y);
    let gold=vec3<f32>(0.54,0.37,0.19);
    let wine=vec3<f32>(0.19,0.045,0.052);
    let linen=vec3<f32>(0.58,0.49,0.33);
    var carpet=mix(wine,vec3<f32>(0.10,0.027,0.032),ns_mask(edge,1.15,aa));
    carpet=mix(carpet,gold,ns_band(edge,2.0,0.35,aa)*0.9);
    carpet=mix(carpet,linen,ns_band(edge,3.1,0.16,aa)*0.65);
    if kind==20.0 {
        carpet=mix(vec3<f32>(0.30,0.16,0.085),carpet,0.42);
        let arrow=vec2<f32>(abs((fract(local.x/16.0)-0.5)*16.0),local.y-8.0);
        let chevron=ns_band(arrow.y+arrow.x,2.0,0.65,aa)*ns_mask(arrow.x,4.5,aa)*ns_mask(abs(arrow.y),3.5,aa);
        carpet=mix(carpet,linen,chevron);
    } else {
        let centered=abs(local-extent*0.5);
        let border=max(centered.x/14.,centered.y/11.);
        carpet=mix(carpet,gold,ns_band(border,1.,0.045,max(0.025,aa/14.)));
        carpet=mix(carpet,linen,ns_band(border,0.89,0.020,max(0.025,aa/14.))*0.7);
        // An envelope motif preserves the original dispatcher's central crest.
        let mailbox=max(centered.x/6.0,centered.y/4.7);
        let flap=ns_band(centered.x*0.55+local.y-16.,1.,0.3,aa)*ns_mask(centered.x,5.4,aa);
        carpet=mix(carpet,gold,max(ns_band(mailbox,1.,0.07,max(0.025,aa/6.)),flap));
        let side=vec2<f32>(abs(abs(local.x-32.)-23.),abs(local.y-16.));
        carpet=mix(carpet,gold,ns_band(side.x+side.y,3.2,0.3,aa)*0.7);
    }
    return mix(timber,carpet*ns_weave(local,aa),smoothstep(0.28-aa,0.28+aa,edge));
}
// The restored Minnesota Hall of Fame: exactly its old broad burgundy
// record court and axial gold-bound entry runner, not the raw beige donor.
fn ns_hall_of_fame_floor(p:vec2<f32>,aa:f32)->vec3<f32> {
    let oak=ns_wood(p,0.0,aa)*vec3<f32>(1.48,1.36,1.18);
    let main=p-vec2<f32>(112.,64.);
    let medge=min(min(main.x,128.-main.x),min(main.y,96.-main.y));
    let runner=p-vec2<f32>(160.,160.);
    // The carpet is one physical textile, with the axial runner
    // overlapping the broad court through its border width. The old
    // union of two touching SDFs gave edge=0 across the entire throat.
    let redge=min(min(runner.x,32.-runner.x),min(runner.y+18.,64.-runner.y));
    let edge=max(medge,redge);
    let wine=vec3<f32>(0.27,0.052,0.082);
    let gold=vec3<f32>(0.70,0.54,0.28);
    let dark=vec3<f32>(0.10,0.024,0.046);
    var rug=mix(wine,dark,ns_mask(edge,1.2,aa));
    rug=mix(rug,gold,ns_band(edge,2.8,0.60,aa));
    rug=mix(rug,dark,ns_band(edge,5.0,0.35,aa)*0.85);
    rug=mix(rug,gold,ns_band(edge,6.4,0.25,aa)*0.82);
    if medge>8.0 {
        let dot=abs(fract(main/16.0+vec2<f32>(0.5))-vec2<f32>(0.5))*16.;
        rug=mix(rug,gold,ns_mask(dot.x+dot.y,1.55,aa)*0.92);
    }
    if redge>4.0 && runner.y>50.0 {
        let arrow=vec2<f32>(abs((fract(runner.x/16.)-0.5)*16.),runner.y-56.);
        let mark=ns_band(arrow.y+arrow.x,2.0,0.64,aa)*ns_mask(arrow.x,4.3,aa)*ns_mask(abs(arrow.y),3.3,aa);
        rug=mix(rug,gold,mark);
    }
    return mix(oak,rug*ns_weave(p,aa),smoothstep(0.25-aa,0.25+aa,edge));
}
// North Bell bridge: actual fine marine teak, nautical woven aisle,
 // docking chevrons and the existing brass compass inlay at its source size.
fn ns_north_bell_bridge(p:vec2<f32>,aa:f32)->vec3<f32> {
    let teak=ns_wood(p*vec2<f32>(1.0,1.35),0.0,aa)*vec3<f32>(1.42,1.13,0.79);
    let local=p-vec2<f32>(64.,96.);
    let edge=min(min(local.x,32.-local.x),min(local.y,48.-local.y));
    let navy=vec3<f32>(0.055,0.17,0.24);
    let brass=vec3<f32>(0.58,0.40,0.17);
    let bone=vec3<f32>(0.69,0.65,0.48);
    let q=p-vec2<f32>(144.,120.);
    let compass=ns_ellipse(q,vec2<f32>(27.,20.5));
    let a=max(0.008,aa/20.5);
    // The original native medallion is a sharp eight-point navigation
    // rose, with longer cardinal needles and distinct shaded facets.
    // Its radius/center and flat floor ownership remain unchanged.
    var disk=teak;
    let walnut=vec3<f32>(0.16,0.085,0.043);
    let gold=vec3<f32>(0.67,0.48,0.22);
    let parchment=vec3<f32>(0.77,0.61,0.38);
    disk=mix(disk,walnut,ns_mask(compass,1.0,a));
    disk=mix(disk,gold,ns_mask(compass,0.965,a));
    disk=mix(disk,walnut,ns_mask(compass,0.918,a));
    disk=mix(disk,bone,ns_band(compass,0.892,0.014,a));
    disk=mix(disk,parchment,ns_mask(compass,0.866,a));
    disk=mix(disk,walnut,ns_band(compass,0.79,0.012,a)*0.72);
    let unit=q/vec2<f32>(27.,20.5);
    let pi=3.14159265;
    let angle=atan2(unit.y,select(unit.x,1.0,length(unit)<0.00001));
    let sector=floor(angle/(pi/4.0)+0.5);
    let heading=sector*pi/4.0;
    let axis=vec2<f32>(cos(heading),sin(heading));
    let along=dot(unit,axis);
    let across=dot(unit,vec2<f32>(-axis.y,axis.x));
    let cardinal=abs(sector-2.0*round(sector/2.0))<0.1;
    let length_tip=select(0.61,0.74,cardinal);
    let width=select(0.115,0.185,cardinal);
    // Each faceted triangular needle converges to a true sharp point.
    let taper=abs(across)-width*(1.0-along/length_tip);
    let star=ns_mask(taper,0.0,a)*ns_mask(-along,0.0,a)
        *ns_mask(along,length_tip,a);
    let facet=mix(vec3<f32>(0.29,0.125,0.045),vec3<f32>(0.69,0.39,0.105),
        smoothstep(-a,a,across));
    disk=mix(disk,facet,star);
    let tick_phase=abs(sin(angle*8.0));
    let ticks=ns_mask(tick_phase,0.115,a*6.0)*ns_band(compass,0.822,0.019,a);
    disk=mix(disk,walnut,ticks);
    let hub=abs(unit.x)+abs(unit.y);
    disk=mix(disk,walnut,ns_mask(hub,0.13,a));
    disk=mix(disk,gold,ns_mask(hub,0.092,a));
    disk=mix(disk,walnut,ns_mask(length(unit),0.031,a));
    var rug=mix(vec3<f32>(0.055,0.28,0.37),navy,ns_mask(edge,1.0,aa));
    rug=mix(rug,bone,ns_band(edge,2.15,0.32,aa)*0.92);
    let repeat=abs(fract(local/8.+vec2<f32>(0.5))-vec2<f32>(0.5))*8.;
    rug=mix(rug,navy,ns_band(repeat.x+repeat.y,1.1,0.24,aa)*0.64);
    var col=mix(disk,rug*ns_weave(local,aa),smoothstep(0.12-aa,0.12+aa,edge));
    let mat=p-vec2<f32>(64.,144.);
    let border=min(min(mat.x,32.-mat.x),min(mat.y,16.-mat.y));
    var threshold=mix(vec3<f32>(0.37,0.21,0.07),navy,ns_mask(border,0.9,aa));
    let v=vec2<f32>(abs(mat.x-16.),mat.y-8.);
    let arrow=max(ns_band(v.y+v.x*0.48,2.2,0.48,aa),ns_band(v.y+v.x*0.48,-2.2,0.48,aa))*ns_mask(v.x,6.5,aa);
    threshold=mix(threshold,bone,arrow);
    col=mix(col,threshold*ns_weave(mat,aa),smoothstep(0.12-aa,0.12+aa,border));
    return col;
}
fn ns_medtech_floor(p:vec2<f32>,kind:f32,aa:f32)->vec3<f32> {
    let factory=kind==25.0;
    let local=fract(p/16.0)*16.0;
    let edge=min(min(local.x,16.-local.x),min(local.y,16.-local.y));
    let joint=ns_mask(edge,0.42,aa);
    let tint=select(vec3<f32>(0.68,0.77,0.77),vec3<f32>(0.49,0.56,0.59),factory);
    var col=tint*(0.97+0.045*town_grain(p*0.8));
    col=mix(col,tint*0.65,joint*0.78);
    if factory {
        let area=(p.x>=32.0 && p.x<288.0 && p.y>=64.0 && p.y<80.0);
        let tail=(p.x>=128.0 && p.x<192.0 && p.y>=80.0 && p.y<86.0);
        let aisle=(p.x>=224.0 && p.x<256.0 && p.y>=128.0 && p.y<192.0);
        if area || tail || aisle {
            let yellow=vec3<f32>(0.85,0.61,0.16);
            let diagonal=ns_mask(fract((p.x+p.y)/7.0),0.45,max(0.025,aa/7.0));
            let chevron=area && p.y<68.0;
            col=select(yellow,mix(yellow,vec3<f32>(0.16,0.20,0.21),diagonal),chevron);
            col*=0.98+0.04*town_grain(p*1.2);
            col=mix(col,col*0.84,joint*0.24);
        }
    }
    return col;
}
fn training_rect(p:vec2<f32>,center:vec2<f32>,half:vec2<f32>,radius:f32)->f32{
    let q=abs(p-center)-half+vec2<f32>(radius);
    return length(max(q,vec2<f32>(0.0)))+min(max(q.x,q.y),0.0)-radius;
}
fn training_court(p:vec2<f32>,kind:f32,aa:f32)->vec3<f32> {
    let join=abs(fract(p.y/8.0+0.5)-0.5)*8.;
    let q=abs(fract(p/16.0+vec2<f32>(0.5))-vec2<f32>(0.5))*16.;
    let seam=select(ns_mask(join,0.35,aa),ns_mask(min(q.x,q.y),0.4,aa),kind==1.0);
    let oak=select(vec3<f32>(0.45,0.33,0.20),vec3<f32>(0.43,0.40,0.32),kind==1.0);
    var col=mix(oak,oak*0.68,seam*0.70)*(0.97+0.05*town_grain(p*0.8));
    let cream=vec3<f32>(0.86,0.78,0.52);
    let red=vec3<f32>(0.39,0.14,0.12);
    let blue=vec3<f32>(0.10,0.28,0.35);
    if kind==0.0 {
        let s=training_rect(p,vec2<f32>(128.,106.),vec2<f32>(64.,38.),10.0);
        col=mix(col,blue,(1.0-smoothstep(-aa,aa,s)));
        col=mix(col,cream,ns_band(s,-5.,0.75,aa));
        let delta=p-vec2<f32>(128.,106.);
        col=mix(col,cream,ns_band(length(delta),23.,0.75,aa));
        let star=min(abs(delta.x)*3.6+abs(delta.y),abs(delta.x)+abs(delta.y)*3.6);
        col=mix(col,cream,ns_mask(star,25.,aa));
        let side=abs(delta.x);
        col=mix(col,cream,ns_band(delta.y,0.,0.65,aa)*smoothstep(30.-aa,30.+aa,side)*ns_mask(side,54.,aa));
    }else if kind==1.0 {
        let d=abs(p-vec2<f32>(128.,104.));
        let oct=max(max(d.x-80.,d.y-40.),(d.x+d.y-104.)*0.7071);
        let stone=vec3<f32>(0.30,0.32,0.29);
        col=mix(col,stone,(1.0-smoothstep(-aa,aa,oct)));
        col=mix(col,cream,ns_band(oct,-3.0,1.,aa));
        col=mix(col,stone*0.62,ns_band(oct,-8.0,0.8,aa));
        col=mix(col,cream,ns_band(length(d),18.0,0.9,aa));
        col=mix(col,cream,ns_band(d.x+d.y,14.,0.8,aa));
        let safety=training_rect(vec2<f32>(d.x,d.y),vec2<f32>(54.,0.),vec2<f32>(8.,15.),1.);
        let hazard=select(vec3<f32>(0.43,0.37,0.23),cream,fract((p.x+p.y)/7.)>0.55);
        col=mix(col,hazard,(1.0-smoothstep(-aa,aa,safety)));
    }else if kind==2.0 {
        let lane=vec2<f32>(abs(p.x-128.)-44.,p.y-104.);
        let s=training_rect(lane,vec2<f32>(0.),vec2<f32>(36.,40.),1.);
        col=mix(col,red,(1.0-smoothstep(-aa,aa,s)));
        col=mix(col,cream,ns_band(s,-2.,0.9,aa));
        col=mix(col,cream,ns_band(abs(lane.y),25.,0.7,aa)*ns_mask(abs(lane.x),28.,aa));
        col=mix(col,cream,ns_band(length(lane),10.8,0.7,aa));
        col=mix(col,cream,ns_mask(min(abs(lane.x),abs(lane.y)),0.55,aa)*ns_mask(length(lane),13.,aa));
    }else{
        let d=p-vec2<f32>(144.,104.);
        let s=training_rect(d,vec2<f32>(0.),vec2<f32>(80.,56.),1.);
        col=mix(col,red,(1.0-smoothstep(-aa,aa,s)));
        col=mix(col,cream,ns_band(s,-3.,1.1,aa));
        col=mix(col,cream,ns_band(s,-12.,0.8,aa));
        col=mix(col,cream,ns_band(length(d),20.,0.8,aa));
        col=mix(col,cream,ns_band(d.y,0.,0.7,aa)*smoothstep(22.-aa,22.+aa,abs(d.x))*ns_mask(abs(d.x),63.,aa));
        let corner=training_rect(abs(d),vec2<f32>(60.,36.),vec2<f32>(8.,8.),1.);
        col=mix(col,red*0.48,(1.0-smoothstep(-aa,aa,corner)));
        col=mix(col,cream,ns_band(corner,-1.,0.7,aa));
    }
    return col;
}
// Only the exact Cargo Basement plain steel floor is assigned kind 26.
// Industrial brushed panels, subtle use-polish and the native upper-left
// bevel survive low-angle battle framing without false raised obstacles.
fn ns_cargo_steel(p:vec2<f32>,aa:f32)->vec3<f32> {
    let plate=floor(p/32.0);
    let q=p-plate*32.0;
    let edge=min(min(q.x,32.0-q.x),min(q.y,32.0-q.y));
    let micro=1.0-smoothstep(0.40,2.0,aa);
    let brush=town_grain(vec2<f32>(p.x*0.22,p.y*2.1));
    let grit=town_grain(p*1.76);
    let wear=town_grain(vec2<f32>(p.x*0.046,p.y*0.09));
    let plate_tone=town_grain(plate+vec2<f32>(21.0,17.0));
    var col=vec3<f32>(0.31,0.39,0.445)*(0.91+plate_tone*0.125+wear*0.09
        +(brush-0.5)*0.20*micro+(grit-0.5)*0.10*micro);
    col=mix(col,vec3<f32>(0.10,0.16,0.20),ns_mask(edge,0.70,aa)*0.88);
    let lit=min(q.x,q.y);
    col=mix(col,vec3<f32>(0.55,0.66,0.71),ns_band(lit,1.40,0.28,aa)*0.72);
    let bolt=length(abs(q-vec2<f32>(16.0))-vec2<f32>(13.0));
    col=mix(col,vec3<f32>(0.15,0.21,0.25),ns_mask(bolt,0.90,aa)*0.88);
    col=mix(col,vec3<f32>(0.59,0.66,0.67),ns_band(bolt,0.76,0.12,aa)*0.57);
    return col;
}
// The room chart spans the full floor including the space below cabinets.
// Work in source pixels. Grain and joints follow each individual slat.
fn ns_residential(p:vec2<f32>,kind:f32,aa:f32)->vec3<f32> {
    if kind==29.0 {
        return ns_stone(p,aa)*vec3<f32>(1.16,1.29,1.74);
    }
    var wood=p;
    var width=6.4;
    var course=floor(p.y/width);
    var run=32.0+mineral_hash(vec3<f32>(course,5.2,1.7))*16.0;
    var along=p.x+mineral_hash(vec3<f32>(course,3.1,5.2))*28.0;
    var board=vec2<f32>(floor(along/run),course);
    var side_gain=1.0;
    if kind==28.0 {
        // Four-to-one strips with their short ends against the adjacent
        // long edge. The two halves of each diagonal repeat interlock.
        width=4.25;
        run=width*4.0;
        let q=vec2<f32>(p.x+p.y,p.y-p.x)*0.70710678;
        let lattice=floor(q/width);
        let vertical=fract((lattice.x+lattice.y)/8.0)>=0.5;
        wood=select(q,q.yx,vertical);
        course=floor(wood.y/width);
        along=wood.x+course*width-select(0.0,run,vertical);
        board=vec2<f32>(floor(along/(2.0*run)),course+select(0.0,113.0,vertical));
        side_gain=select(0.942,1.061,vertical);
    }
    let salt=mineral_hash(vec3<f32>(board,5.6));
    let local=vec2<f32>(fract(along/run)*run,fract(wood.y/width)*width);
    let ends=min(local,vec2<f32>(run,width)-local);
    let seam=min(ends.x,ends.y);
    let curl=mineral_field(vec3<f32>(wood*vec2<f32>(0.055,0.311),salt*9.8));
    let knot=(local-vec2<f32>(run*(0.19+salt*0.63),width*0.55))*vec2<f32>(0.37,1.37);
    let radius=length(knot);
    let burl=smoothstep(0.73,0.96,salt);
    let warp=burl*exp(-0.56*radius*radius);
    let growth=wood.y*4.161+wood.x*0.081+2.714*curl+salt*7.31+warp*4.43;
    let detail=1.0-smoothstep(0.19,0.78,aa);
    let line=pow(0.5+0.5*sin(growth),4.0);
    let grain=(0.866+salt*0.171+curl*0.121)*side_gain
        -0.093*line*detail-warp*(0.12+0.25*detail)*ns_mask(radius,0.75,aa);
    let bevel=ns_band(seam,0.28,0.094,aa);
    let joint=ns_mask(seam,0.101,aa);
    return vec3<f32>(grain*(1.0-0.37*joint)+0.058*bevel);
}
// The four branch halls have a 64 x 16 floor mosaic below the benches.
// Union Depot retains its own larger source painting.
fn ns_rail_medallion(p:vec2<f32>,stop:f32,aa:f32,stone:vec3<f32>)->vec3<f32> {
    var center=vec2<f32>(176.0,232.0);
    if stop==1.0 {center.y=264.0;}
    if stop==2.0 {center.x=160.0;}
    if stop==3.0 {center=vec2<f32>(208.0,264.0);}
    let q=vec2<f32>(abs(p.x-center.x),p.y-center.y);
    if q.x>32.0 || abs(q.y)>8.0 || stop==4.0 {return stone;}
    let metal=vec3<f32>(1.34,1.12,0.74);
    let enamel=vec3<f32>(0.126,0.247,0.287);
    var color=stone;
    for(var i=0;i<3;i=i+1){
        let j=f32(i);
        let y=q.y+3.65-3.09*j;
        let d=max(max(8.3-q.x,q.x+1.52*y-28.7+5.91*j),abs(y)-0.83);
        color=mix(color,enamel,ns_mask(d,0.18,aa));
        color=mix(color,metal,ns_mask(d+0.37*y,-0.24,aa));
    }
    let rail=ns_band(q.x-0.65*(q.y-4.0),3.47,0.62,aa)*smoothstep(2.03,3.22,q.y)
        *(1.0-smoothstep(6.21,7.36,q.y));
    color=mix(color,enamel,rail);
    let d=length(max(abs(q-vec2<f32>(0.0,-1.23))-vec2<f32>(3.621,2.864),vec2<f32>(0.0)));
    color=mix(color,enamel,ns_mask(d,2.57,aa));
    color=mix(color,metal,ns_mask(d,1.59,aa));
    let glass=ns_ops_box(q,vec2<f32>(0.54,-3.04),vec2<f32>(4.669,3.481),aa);
    color=mix(color,enamel,glass);
    color=mix(color,enamel,ns_band(q.y,-3.47,0.39,aa)*ns_mask(q.x,5.196,aa));
    let light=length(q-vec2<f32>(0.,2.439));
    color=mix(color,enamel,ns_mask(light,1.846,aa));
    return mix(color,vec3<f32>(1.773,1.643,1.194),ns_mask(light,0.898,aa));
}

fn ns_rail_floor(p:vec2<f32>,kind:f32,aa:f32)->vec3<f32> {
    let platform=kind<35.0;
    let hall=kind>=35.0 && kind<40.0;
    let stop=kind-select(select(40.0,35.0,hall),30.0,platform);
    var q=p;
    var slab=vec2<f32>(16.);
    if hall && stop==0.0 {
        slab=vec2<f32>(16.0,8.0);
        q.x+=floor(q.y/8.0)*8.0;
    }
    if hall && stop==4.0 {slab=vec2<f32>(24.0);}
    if kind>=40.0 {q=vec2<f32>(p.x+p.y,p.y-p.x);}
    let local=abs((fract(q/slab+0.5)-0.5)*slab);
    let joint=min(local.x,local.y);
    let cloud=mineral_field(vec3<f32>(p*0.058,5.735));
    let fleck=mineral_field(vec3<f32>(p*1.377,8.492));
    let batch=mineral_field(vec3<f32>(floor(q/slab)*4.77,23.632));
    let resolved=1.0-smoothstep(0.36,1.26,aa);
    let grain=(cloud-0.5)*0.143+(fleck-0.5)*resolved*select(0.163,0.357,stop==1.0);
    var stone=vec3<f32>(1.0+grain+(batch-0.5)*0.165);
    stone*=1.0-ns_mask(joint,0.363,aa)*0.46+ns_band(joint,0.582,0.131,aa)*0.184;
    if platform {
        let edge=abs(p.y-104.36);
        let pad=length(vec2<f32>((fract(p.x/3.212)-0.5)*3.212,p.y-100.923));
        stone=mix(stone,vec3<f32>(1.438,1.127,0.584),ns_mask(edge,1.282,aa));
        stone=mix(stone,vec3<f32>(0.577,0.472,0.363),ns_mask(pad,0.864,aa));
        stone=mix(stone,vec3<f32>(1.562,1.277,0.669),ns_mask(pad,0.608,aa));
        return mix(stone,vec3<f32>(1.339,1.122,0.693),ns_band(p.y,128.0,0.864,aa));
    }
    if hall {
        if stop==2.0 {
            stone=ns_wood(p.yx,0.0,aa)*vec3<f32>(3.521,6.671,13.20);
        }
        if stop==3.0 || stop==4.0 {
            let diamond=ns_mask(local.x+local.y,select(1.849,2.713,stop==4.0),aa);
            stone=mix(stone,vec3<f32>(0.188,0.361,0.428),diamond);
            stone=mix(stone,vec3<f32>(1.514,1.229,0.646),ns_mask(local.x+local.y,1.063,aa));
        }
        return ns_rail_medallion(p,stop,aa,stone);
    }
    return stone;
}

// A full mechanical bearing scale at Split Rock, white enamel over steel
// in Grand Marais. The native roundels share their exact axes with the lamps.
fn ns_lantern_deck(p: vec2<f32>, modern: bool, aa: f32) -> vec3<f32> {
    let q = p - select(vec2<f32>(128.0, 96.0), vec2<f32>(112.0, 80.0), modern);
    let radius = select(37.0, 45.0, modern);
    let d = length(q);
    var pigment = vec3<f32>(0.0);
    if modern {
        pigment = ns_cargo_steel(p, aa) * vec3<f32>(0.69, 0.89, 0.94);
    } else {
        pigment = ns_wood(p, 0.0, aa) * vec3<f32>(1.16, 1.17, 1.00);
    }
    let trim = select(vec3<f32>(0.77, 0.49, 0.17), vec3<f32>(0.77, 0.84, 0.79), modern);
    let dark = select(vec3<f32>(0.052, 0.107, 0.105), vec3<f32>(0.056, 0.151, 0.195), modern);
    pigment = mix(pigment, dark, ns_band(d, radius, 3.71, aa) * 0.92);
    pigment = mix(pigment, trim, ns_band(abs(d - radius), 3.06, 0.47, aa));
    // Closest radial line on a 48-division scale. Minor graduations taper
    // out at distance and cardinal points stay clear at a walking zoom.
    let angle = atan2(q.y, q.x + 0.00001) * 7.63943727;
    let degree = round(angle);
    let major = abs(degree - round(degree / 6.0) * 6.0) < 0.1;
    let width = select(0.24, 0.61, major);
    let mark = ns_mask(abs(angle - degree) * 0.130899694 * d, width, aa)
        * ns_band(d, radius + select(1.03, 0.0, major), select(1.11, 2.44, major), aa);
    pigment = mix(pigment, trim, mark);
    let rose = abs(q.x) + abs(q.y);
    let pointer = max(rose - radius - 11.0, min(abs(q.x), abs(q.y)) * 2.16 + d - radius - 10.4);
    let points = ns_mask(pointer, 0.0, aa) * smoothstep(radius + 3.3, radius + 4.6, d);
    let north = select(trim, vec3<f32>(0.72, 0.115, 0.057), q.y < -radius);
    return mix(pigment, north, points);
}
fn ns_floor_color(p:vec2<f32>,kind:f32,aa:f32)->vec3<f32> {
    if kind>=45.0 {return ns_lantern_deck(p,kind==45.0,aa);}
    if kind>=30.0 {return ns_rail_floor(p,kind,aa);}
    if kind>=27.0 {return ns_residential(p,kind,aa);}
    if kind==26.0 {return ns_cargo_steel(p,aa);}
    if kind>=24.0 {return ns_medtech_floor(p,kind,aa);}
    if kind==23.0 {return ns_north_bell_bridge(p,aa);}
    if kind==22.0 {return ns_hall_of_fame_floor(p,aa);}
    if kind==21.0 {
        let local=p-vec2<f32>(64.,176.);
        let edge=min(min(local.x,32.-local.x),min(local.y,16.-local.y));
        let binding=ns_mask(edge,0.85,aa);
        let d=abs((fract(local.x/4.0+0.5)-0.5)*4.)+abs(min(local.y,16.-local.y)-2.1);
        let stitch=ns_band(d,1.15,0.24,aa);
        var cloth=mix(vec3<f32>(0.34,0.095,0.055),vec3<f32>(0.15,0.046,0.032),binding);
        cloth=mix(cloth,vec3<f32>(0.60,0.49,0.31),stitch*0.72);
        return cloth*ns_weave(local,aa);
    }
    if kind>=18.0 {return ns_dispatcher_floor(p,kind,aa);}
    if kind>=15.0 {return ns_industrial_floor(p,kind,aa);}
    if kind<=2.0 {return ns_wood(p,kind,aa);}
    if kind<=4.0 {return ns_runner(p,kind,aa);}
    let stone=ns_stone(p,aa);
    if kind==5.0 {return stone;}
    let gold=vec3<f32>(0.54,0.37,0.15);
    let navy=vec3<f32>(0.045,0.10,0.16);
    if kind==6.0 {
        let local=p-vec2<f32>(32.0,64.0);
        var col=mix(stone,vec3<f32>(0.33,0.29,0.21),max(ns_band(local.y,29.,0.25,aa),ns_band(local.y,34.,0.25,aa))*0.70);
        for(var i=0u;i<4u;i=i+1u) {
            let cx=select(48.0+f32(i)*64.0,304.0,i==3u);
            let q=local-vec2<f32>(cx,20.0);
            let d=length(q);
            let tint=select(select(vec3<f32>(0.42,0.095,0.09),vec3<f32>(0.11,0.30,0.48),i==1u),select(vec3<f32>(0.58,0.37,0.09),vec3<f32>(0.10,0.37,0.31),i==3u),i>=2u);
            col=mix(col,gold,ns_mask(d,12.3,aa));
            col=mix(col,tint,ns_mask(d,10.4,aa));
            col=mix(col,vec3<f32>(0.84,0.79,0.62),ns_mask(abs(q.x)+abs(q.y),3.4,aa));
        }
        return col;
    }
    if kind==7.0 || kind==8.0 {
        let local=p-vec2<f32>(select(32.0,256.0,kind==8.0),128.0);
        let edge=min(min(local.x,128.-local.x),min(local.y,96.-local.y));
        let cut=min(min(local.x+local.y,128.-local.x+local.y),min(local.x+96.-local.y,224.-local.x-local.y));
        let shape=min(edge,cut*0.7071-5.65);
        let color=select(vec3<f32>(0.065,0.25,0.24),vec3<f32>(0.075,0.17,0.32),kind==8.0);
        var rug=mix(color,navy,ns_mask(shape,2.9,aa));
        rug=mix(rug,gold,ns_band(shape,4.9,0.45,aa));
        rug=mix(rug,color*1.3,ns_band(shape,7.5,0.30,aa));
        let d=abs(fract(local.x/12.0+0.5)-0.5)+abs(fract(local.y/12.0+0.5)-0.5);
        rug+=vec3<f32>(0.026,0.030,0.022)*ns_mask(d,0.065,max(0.008,aa/12.));
        return mix(stone,rug*ns_weave(local,aa),smoothstep(0.5-aa,0.5+aa,shape));
    }
    if kind==9.0 {return ns_compass(p,vec2<f32>(208.,176.),vec2<f32>(30.,22.),aa,stone);}
    if kind>=10.0 && kind<=12.0 {
        let local=p-vec2<f32>(16.,16.);
        let q=abs(local-vec2<f32>(64.,56.));
        let shape=max(max(q.x/54.,q.y/40.),(q.x+q.y)/75.);
        let a=max(0.006,aa/40.);
        let hue=select(select(vec3<f32>(0.40,0.075,0.09),vec3<f32>(0.095,0.28,0.47),kind==11.0),vec3<f32>(0.49,0.30,0.08),kind==12.0);
        var result=mix(stone,navy,ns_mask(shape,1.04,a));
        result=mix(result,hue,ns_mask(shape,0.98,a));
        result=mix(result,gold,ns_band(shape,0.90,0.015,a));
        result=mix(result,stone*0.83,ns_mask(shape,0.83,a));
        for(var i=0u;i<2u;i=i+1u) {
            let d=ns_ellipse(local-vec2<f32>(40.+f32(i)*48.,56.),vec2<f32>(10.,8.5));
            result=mix(result,hue,ns_mask(d,1.,max(0.02,aa/8.5)));
            result=mix(result,gold,ns_band(d,0.76,0.07,max(0.02,aa/8.5)));
        }
        return result;
    }
    if kind==13.0 {
        let local=p-vec2<f32>(192.,64.);
        let edge=min(min(local.x,128.-local.x),min(local.y,96.-local.y));
        let cut=min(min(local.x+local.y,128.-local.x+local.y),min(local.x+96.-local.y,224.-local.x-local.y));
        let shape=min(edge,cut*0.7071-5.65);
        // Exact native court crop (192,64) to (320,160), not generic
        // field texture. Six alternating 12px courses have pale green
        // scoring lines, a center axis, paired side boxes and two rings.
        let band=floor(local.y/12.0);
        let darkgreen=vec3<f32>(0.043,0.22,0.24);
        let mintgreen=vec3<f32>(0.105,0.44,0.34);
        var green=mix(darkgreen,mintgreen,band-2.0*floor(band/2.0));
        green *= 0.99+0.016*sin(local.y*0.42);
        let line=vec3<f32>(0.70,0.91,0.70);
        let within_width=smoothstep(9.5-aa,9.5+aa,local.x)*(1.0-smoothstep(117.5-aa,117.5+aa,local.x));
        var crossbars=0.0;
        for(var j=0u;j<6u;j=j+1u){
            crossbars=max(crossbars,ns_band(local.y,13.+12.*f32(j),0.43,aa));
        }
        green=mix(green,line,crossbars*within_width);
        let across=smoothstep(9.5-aa,9.5+aa,local.y)*(1.0-smoothstep(85.5-aa,85.5+aa,local.y));
        green=mix(green,line,ns_band(local.x,64.,0.45,aa)*across);
        let box_depth=smoothstep(25.5-aa,25.5+aa,local.y)*(1.0-smoothstep(70.5-aa,70.5+aa,local.y));
        let boxes=max(ns_band(local.x,33.,0.45,aa),ns_band(local.x,94.,0.45,aa));
        let box_leg=max(
            smoothstep(13.5-aa,13.5+aa,local.x)*(1.0-smoothstep(33.5-aa,33.5+aa,local.x)),
            smoothstep(93.5-aa,93.5+aa,local.x)*(1.0-smoothstep(113.5-aa,113.5+aa,local.x))
        );
        green=mix(green,line,max(boxes*box_depth,ns_band(local.y,70.,0.42,aa)*box_leg));
        let circle=ns_ellipse(local-vec2<f32>(64.,48.),vec2<f32>(23.,22.));
        let ca=max(0.007,aa/22.);
        green=mix(green,navy,ns_band(circle,1.0,0.057,ca));
        green=mix(green,line,ns_band(circle,0.98,0.025,ca));
        green=mix(green,line,ns_band(circle,0.86,0.022,ca));
        green=ns_compass(local,vec2<f32>(64.,48.),vec2<f32>(10.,10.),aa,green);
        var court=mix(green,navy,ns_mask(shape,4.,aa));
        court=mix(court,gold,ns_band(shape,5.6,0.50,aa));
        return mix(stone,court,smoothstep(0.5-aa,0.5+aa,shape));
    }
    let local=p-vec2<f32>(192.,96.);
    let q=local-vec2<f32>(64.,31.);
    let d=ns_ellipse(q,vec2<f32>(54.,26.));let a=max(0.006,aa/26.);
    var mosaic=mix(stone,vec3<f32>(0.20,0.14,0.26),ns_mask(d,1.,a));
    mosaic=mix(mosaic,gold,ns_band(d,0.89,0.022,a));
    mosaic=mix(mosaic,stone,ns_mask(d,0.79,a));
    mosaic=mix(mosaic,vec3<f32>(0.36,0.23,0.45),ns_band(ns_ellipse(q,vec2<f32>(34.,14.)),1.,0.022,max(0.01,aa/14.)));
    return ns_compass(local,vec2<f32>(64.,31.),vec2<f32>(14.,10.),aa,mosaic);
}

// The spare coordinate of the one-row Northstar finish chart identifies
// surfaces whose light response can't be inferred from roughness alone.
// Reserve the unmarked case for figures with ordinary texture coordinates.
@if((VOXEL_FIELD_PERSON || VOXEL_STAGE_LIGHT) && !PREPASS_PIPELINE)
fn shade_model(surface: PbrInput, physical: vec3<f32>, footprint: f32, finish: i32) -> vec3<f32> {
@if(!VOXEL_STAGE_LIGHT) {
    if terrain.cave_reveal.y > 0.5 || terrain.guide_survey.x > 0.5 { return physical; }
}
    // Ink and polished glass need the actual darks and catchlights at any
    // viewing distance. Pigment scatter here would wash out tiny pupils.
    if finish == 3 || finish == 4 { return physical; }
    let luma = vec3<f32>(0.2126, 0.7152, 0.0722);
    var energy = 0.0;
    var index = 0u;
    for (var i = 0u; i < mesh_view_bindings::lights.n_directional_lights; i += 1u) {
        let strength = dot(mesh_view_bindings::lights.directional_lights[i].color.rgb, luma);
        if strength > energy {
            index = i;
            energy = strength;
        }
    }
@if(VOXEL_STAGE_LIGHT) {
    // Battle has a directional key. The portrait studio uses local lamps.
    // Compare lamp power before falloff so the bands stay on the same key
    // across a turning face. PBR still handles falloff, fill and reflections.
    var direction = vec3<f32>(0.0);
    if energy > 0.0 {
        direction = mesh_view_bindings::lights.directional_lights[index].direction_to_light;
    } else {
        let view = mesh_view_bindings::view.view_from_world * surface.world_position;
        let cluster = clustering::view_fragment_cluster_index(surface.frag_coord.xy,
            view.z, surface.is_orthographic);
        let lamps = clustering::unpack_clusterable_object_index_ranges(cluster);
        for (var i = lamps.first_point_light_index_offset;
                i < lamps.first_spot_light_index_offset; i += 1u) {
            let id = clustering::get_clusterable_object_id(i);
            let lamp = mesh_view_bindings::clustered_lights.data[id];
            let delta = lamp.position_radius.xyz - surface.world_position.xyz;
            let power = dot(lamp.color_inverse_square_range.rgb, luma);
            if power > energy && dot(delta, delta) * lamp.color_inverse_square_range.w < 1.0 {
                energy = power;
                direction = delta / max(length(delta), 0.0001);
            }
        }
    }
    if energy <= 0.0 { return physical; }
    let width = footprint + select(0.0, 0.045, finish == 1);
    let bands = cel_fill(dot(surface.N, direction), width);
    // A lacquered rail or rain-darkened floor still needs the reflected
    // lamp. Leave the battle palette's white flash independent of lighting.
    let matte = smoothstep(0.18, 0.60, surface.material.perceptual_roughness)
        * (1.0 - surface.material.metallic);
    let flash = max(surface.material.emissive.r,
        max(surface.material.emissive.g, surface.material.emissive.b));
    let pigment = physical * mix(vec3<f32>(1.0), bands, matte);
    let paint = cel_paint(pigment, surface.N, direction, width, matte);
    return mix(paint, physical, clamp(flash, 0.0, 1.0));
}
@else {
    if energy <= 0.0 { return physical; }
    let cloth = finish == 0;
    let skin = finish == 1;
    let hair = finish == 2;
    let leather = finish == 5;
    let gain = clamp(energy / 3000.0, 0.0, 1.0);
    let day = smoothstep(0.43, 0.91, gain);
    let sun = mesh_view_bindings::lights.directional_lights[index];
    let direction = sun.direction_to_light;
    let ambient = mesh_view_bindings::lights.ambient_color.rgb;
    let level = max(dot(ambient, luma), 0.0001);
    let sky = mix(vec3<f32>(1.0), ambient / level, 0.35) * min(level / 80.0, 1.0);
    let key = mix(vec3<f32>(1.0), sun.color.rgb / energy, 0.49) * gain;
    let paint = surface.material.base_color.rgb;
    let rough = surface.material.perceptual_roughness;
    let matte = smoothstep(0.29, 0.72, rough) * (1.0 - surface.material.metallic);
    let occlusion = mix(vec3<f32>(1.0), surface.diffuse_occlusion, 0.56);
    // A small sky return keeps the darker cloth folds and faces readable
    // beside lit windows. Without ambient light there is no extra fill.
    let up = smoothstep(-0.58, 0.70, surface.N.y);
    let facing = dot(surface.N, direction);
    let grazing = 1.0 - clamp(abs(dot(surface.N, surface.V)), 0.0, 1.0);
    let edge = grazing * grazing * (0.24 + 0.76 * up);
    if terrain.cave_reveal.z < 0.5 && terrain.sun_plane.z <= 0.0 {
        // Keep the point lights and authored lamp colors on the actual
        // skin. A small broad return lifts the shadow under a hat brim.
        let room = room_diffuse(surface.N, direction, sky, key, occlusion, 0.84, footprint);
        let fill = sky * occlusion * vec3<f32>(0.021, 0.025, 0.033) * (0.68 + 1.90 * edge);
        let amount = 0.17 + 0.36 * matte;
        let indoor = mix(physical * cel_fill(facing, footprint), paint * room + fill, amount);
        return cel_paint(indoor, surface.N, direction, footprint, matte);
    }
    let night = sky * occlusion * (0.14 * paint
        + vec3<f32>(0.008, 0.011, 0.018) * (0.64 + 1.60 * edge));
    let lit = (physical + night * matte * (1.0 - day))
        * mix(cel_fill(facing, footprint), vec3<f32>(1.0), day);
    if day <= 0.0 { return cel_paint(lit, surface.N, direction, footprint, matte); }
    var exposure = 1.0;
    if (sun.flags & DIRECTIONAL_LIGHT_FLAGS_SHADOWS_ENABLED_BIT) != 0u {
        // A hat brim or passing branch should not black out an expression.
        // The physical part retains the rig's NotShadowReceiver treatment.
        let view = mesh_view_bindings::view.view_from_world * surface.world_position;
        let shadow = fetch_directional_shadow(index, surface.world_position,
            surface.world_normal, view.z, surface.frag_coord.xy);
        exposure = mix(0.62, 1.0, cel_visibility(shadow));
    }
    let wrap = 1.0 - smoothstep(0.62, 0.90, rough);
    let width = footprint + 0.032 * wrap + select(0.0, 0.045, skin);
    var figure = clay_diffuse(paint, surface.N, surface.V, direction, sky, key,
        occlusion, exposure, width);
    let bounce = 0.5 - 0.5 * surface.N.y;
    let ground = select(vec3<f32>(0.20, 0.14, 0.10), vec3<f32>(0.12, 0.16, 0.21), skin);
    figure += paint * sky * ground * (0.38 + wrap) * bounce;
    if skin {
        // A narrow warm return on the shadow side of the cheek and ears.
        // Scale with the authored complexion, including the lip color.
        let through = 1.0 - smoothstep(0.0, 0.40, abs(facing + 0.05));
        figure += paint * key * occlusion * vec3<f32>(0.135, 0.088, 0.067)
            * through * exposure;
        // Sky scattered back under a brim follows the rounded form of the
        // face. Keep the sunlit forehead, ink and catchlights separate.
        let shade = 1.0 - exposure * smoothstep(-0.48, 0.46, facing);
        let pigment = sqrt(max(vec3<f32>(0.0), paint));
        figure += pigment * sky * occlusion * vec3<f32>(0.14, 0.15, 0.18)
            * (0.22 + 0.78 * shade) * (0.58 + 0.42 * up);
        let half_vector = normalize(direction + surface.V * 0.97);
        let gleam = smoothstep(0.76, 0.99, dot(surface.N, half_vector));
        figure += key * exposure * occlusion * vec3<f32>(0.056, 0.037, 0.027)
            * gleam * smoothstep(0.01, 0.54, facing);
    } else if cloth || hair || leather {
        // The soft nap of a coat catches the sky at glancing angles. Hair
        // and tanned hide have a more directional, broad satin reflection.
        let fiber = select(0.59, 1.0, cloth);
        let nap = edge * fiber * (0.69 + 0.31 * smoothstep(-0.5, 0.5, facing));
        figure += sky * occlusion * vec3<f32>(0.063, 0.085, 0.115) * nap;
        // A larger patch of blue sky is reflected across curved dark
        // locks and sleeves. Keep deep creases and the undersides dark.
        let open_sky = smoothstep(-0.45, 0.86, reflect(-surface.V, surface.N).y);
        let dark = 1.0 - smoothstep(0.032, 0.28, dot(paint, luma));
        let softness = select(0.45, 1.0, hair);
        figure += sky * occlusion * vec3<f32>(0.026, 0.038, 0.061)
            * (dark * open_sky * softness * up);
        if hair || leather {
            let reflection = dot(reflect(-direction, surface.N), surface.V);
            let roll = smoothstep(select(0.72, 0.45, hair), 1.0, reflection);
            let sheen = roll * smoothstep(-0.10, 0.28, facing);
            figure += key * occlusion * vec3<f32>(0.069, 0.052, 0.039) * sheen * exposure;
        }
    }
    if terrain.sun_plane.z > 0.0 {
        let gap = sun_breaks(surface.world_position.xyz, direction);
        figure *= mix(vec3<f32>(1.0), cloud_light(gap), exposure);
    }
    let weight = max(0.16 + 0.78 * matte, select(0.0, 0.77, hair || leather));
    let amount = day * weight * (1.0 - 0.17 * water_cloud_cover());
    let color = cel_paint(mix(lit, figure, amount), surface.N, direction, width, matte);
    return outdoor_distance(color, surface.world_position, gain, false);
}
}

@if(VOXEL_DISTANT && !PREPASS_PIPELINE)
struct SurfaceOutput {
    @location(0) color: vec4<f32>,
    @builtin(frag_depth) depth: f32,
}
@else
alias SurfaceOutput = FragmentOutput;

@if(VOXEL_DISTANT && !PREPASS_PIPELINE)
struct CrownSample {
    color: vec4<f32>,
    normal_depth: vec4<f32>,
}

@if(VOXEL_DISTANT && !PREPASS_PIPELINE)
fn capture_axes(front: vec3<f32>) -> mat3x3<f32> {
    let right = normalize(select(vec3<f32>(front.z,0.0,-front.x),
        vec3<f32>(1.0,0.0,0.0), front.y > 0.999999));
    return mat3x3<f32>(right, cross(front,right), front);
}

@if(VOXEL_DISTANT && !PREPASS_PIPELINE)
fn capture_frame(tile: vec2<f32>, point: vec3<f32>, eye: vec3<f32>) -> CrownSample {
    let ab = (tile-4.0)*0.125;
    let xz = vec2<f32>(ab.x+ab.y,ab.x-ab.y);
    let front = normalize(vec3<f32>(xz.x,1.0-abs(xz.x)-abs(xz.y),xz.y));
    let basis = capture_axes(front);
    let q = point * basis;
    let slope = eye * basis;
    let grid = vec2<f32>(9.0,18.0);
    // One depth correction in the selected capture's coordinate system.
    let first = (tile+clamp(q.xy*0.5+0.5,vec2<f32>(0.01),vec2<f32>(0.99)))/grid;
    let offset = vec2<f32>(0.0,0.5);
    let depth = textureSampleLevel(base_color_texture,base_color_sampler,first+offset,0.0).a;
    let t = select(0.0,(depth*2.0-1.0-q.z)/max(slope.z,0.1),depth>0.01);
    let uv = (tile+clamp((q.xy+slope.xy*t)*0.5+0.5,vec2<f32>(0.01),vec2<f32>(0.99)))/grid;
    let color = textureSampleLevel(base_color_texture,base_color_sampler,uv,0.0);
    let encoded = textureSampleLevel(base_color_texture,base_color_sampler,uv+offset,0.0);
    let d = (encoded.a*2.0-color.a*(1.0+q.z))/max(slope.z,0.1);
    return CrownSample(color,vec4<f32>(encoded.xyz*2.0-vec3<f32>(color.a), d));
}

@if(VOXEL_DISTANT && !PREPASS_PIPELINE)
fn capture_blend(uv: vec2<f32>, eye: vec3<f32>) -> CrownSample {
    let p = eye.xz / dot(abs(eye),vec3<f32>(1.0));
    let at = vec2<f32>(p.x+p.y,p.x-p.y)*4.0+4.0;
    let lo = min(floor(at),vec2<f32>(7.0));
    let f = at-lo;
    let point = capture_axes(eye)*vec3<f32>(uv,0.0);
    let a = capture_frame(lo,point,eye);
    let b = capture_frame(lo+select(vec2<f32>(0.0,1.0),vec2<f32>(1.0,0.0),f.x>f.y),point,eye);
    let c = capture_frame(lo+1.0,point,eye);
    let w = vec3<f32>(1.0-max(f.x,f.y),abs(f.x-f.y),min(f.x,f.y));
    return CrownSample(a.color*w.x+b.color*w.y+c.color*w.z,
        a.normal_depth*w.x+b.normal_depth*w.y+c.normal_depth*w.z);
}

@fragment
fn fragment(raw: VertexOutput, @builtin(front_facing) is_front: bool) -> SurfaceOutput {
@if((VOXEL_FIELD_PERSON || VOXEL_STAGE_LIGHT) && !PREPASS_PIPELINE) {
    var surface = pbr_input_from_standard_material(raw, is_front);
    let footprint = length(fwidth(surface.N));
@if(VOXEL_MATERIAL_LIGHTING && VOXEL_HDR && DEPTH_PREPASS && NORMAL_PREPASS && !MULTISAMPLED && !PREPASS_PIPELINE)
    let slope = vec2<f32>(dpdx(raw.position.z), dpdy(raw.position.z));
    surface.material.base_color = alpha_discard(surface.material.flags,
        surface.material.alpha_cutoff, surface.material.base_color);
    var color = surface.material.base_color;
    if (surface.material.flags & STANDARD_MATERIAL_FLAGS_UNLIT_BIT) == 0u {
        color = apply_pbr_lighting(surface);
@if(VOXEL_MATERIAL_LIGHTING) {
        var finish = -1;
@if(VOXEL_FIELD_PERSON && VERTEX_UVS_A) {
        if (surface.material.flags & STANDARD_MATERIAL_FLAGS_METALLIC_ROUGHNESS_TEXTURE_BIT) != 0u {
            finish = i32(floor(raw.uv.y * 8.0));
        }
}
        color = vec4<f32>(shade_model(surface, color.rgb, footprint, finish), color.a);
@if(VOXEL_MATERIAL_LIGHTING && VOXEL_HDR && DEPTH_PREPASS && NORMAL_PREPASS && !MULTISAMPLED && !PREPASS_PIPELINE) {
        color = vec4<f32>(color.rgb * (1.0 - 0.62 * contour(raw.position, slope)), color.a);
}
}
    }
    var out: FragmentOutput;
    out.color = main_pass_post_lighting_processing(surface, color);
    return out;
}
@else {
    var in=raw;
@if(VOXEL_DISTANT && !PREPASS_PIPELINE) {
    let sample = capture_blend(raw.uv,raw.world_normal);
    let weight = max(sample.color.a,0.0001);
    let n = sample.normal_depth.xyz;
    let axis = raw.color.xy;
    in.world_normal = normalize(vec3<f32>(axis.x*n.x-axis.y*n.z,n.y+0.00001,axis.y*n.x+axis.x*n.z));
    let to_eye = normalize(mesh_view_bindings::view.world_position - in.world_position.xyz);
    in.world_position += vec4<f32>(to_eye*raw.color.z*sample.normal_depth.w/weight,0.0);
    in.uv = vec2<f32>(0.0);
    in.color = vec4<f32>(sample.color.rgb/weight,sample.color.a);
}
    var source_atlas=false;
    var source_mineral=false;
    var source_concrete=false;
    var source_buoy=false;
@if(VERTEX_UVS_A) {
    source_buoy=in.uv.x>=-9.0 && in.uv.x<=-8.0 && in.uv.y>=0.0 && in.uv.y<=1.0;
    source_concrete=in.uv.x>=-7.0 && in.uv.x<=-6.0 && in.uv.y>=0.0 && in.uv.y<=1.0;
    source_mineral=in.uv.x>=-5.0 && in.uv.x<=-4.0 && in.uv.y>=0.0 && in.uv.y<=1.0;
    source_atlas=(in.uv.x>=-3.0 && in.uv.x<=-2.0 && in.uv.y>=0.0 && in.uv.y<=1.0) || source_mineral || source_concrete || source_buoy;
    if source_atlas {in.uv.x=select(select(select(-2.0,-4.0,source_mineral),-6.0,source_concrete),-8.0,source_buoy)-in.uv.x;}
}
    // Decode before the standard atlas sample and every mask/prepass path.
    var surface = pbr_input_from_standard_material(in, is_front);
@if(VOXEL_DISTANT && !PREPASS_PIPELINE) {
    surface.material.base_color = in.color;
    surface.N = in.world_normal;
    surface.world_normal = in.world_normal;
}
@if(VOXEL_MATERIAL_LIGHTING && VOXEL_HDR && DEPTH_PREPASS && NORMAL_PREPASS && !MULTISAMPLED && !PREPASS_PIPELINE)
    let slope = vec2<f32>(dpdx(in.position.z), dpdy(in.position.z));
@if(!PREPASS_PIPELINE)
    let normal_footprint = length(fwidth(surface.world_normal));
    source_atlas=source_atlas && (surface.material.flags & STANDARD_MATERIAL_FLAGS_BASE_COLOR_TEXTURE_BIT)!=0u;
    source_buoy=source_buoy && source_atlas;
    source_mineral=source_mineral && source_atlas;
    if source_mineral {
        let native=surface.material.base_color.rgb;
        let value=(dot(native,vec3<f32>(0.2126,0.7152,0.0722))*0.58
            +max(max(native.r,native.g),native.b)*0.42)*0.68;
        let mineral=vec3<f32>(0.90,0.96,1.0)*value;
        surface.material.base_color=vec4<f32>(mix(native,mineral,0.90),surface.material.base_color.a);
    }
    let world_dx = dpdx(surface.world_position.xyz);
    let world_dy = dpdy(surface.world_position.xyz);
    source_concrete=source_concrete && source_atlas;
    if source_concrete {
        let p=(surface.world_position.xz+terrain.water_enabled.zw)
            /max(terrain.water_enabled.y,0.001);
        let pixel=max(length(world_dx.xz),length(world_dy.xz))
            /max(terrain.water_enabled.y,0.001);
        let fine=1.0-smoothstep(0.5,1.5,pixel*42.0);
        let grain=(town_grain(p*42.0)-0.5)*0.13*fine;
        let weather=(town_grain(p*0.85)-0.5)*0.065;
        let slab=(town_grain(floor(p*0.5)+vec2<f32>(17.0,31.0))-0.5)*0.08;
        let native=surface.material.base_color.rgb;
        let value=dot(native,vec3<f32>(0.2126,0.7152,0.0722));
        let concrete=mix(native,vec3<f32>(value),0.65);
        let pigment=vec3<f32>(0.66,0.65,0.63)*(1.0+grain+weather+slab);
        surface.material.base_color=vec4<f32>(concrete*pigment,surface.material.base_color.a);
    }
@if(VERTEX_UVS_A)
    let uv_dx = dpdx(in.uv);
@if(VERTEX_UVS_A)
    let uv_dy = dpdy(in.uv);
    var water_normal = surface.world_normal;
    // Fresnel, source crest, exposed sky strength and active optical surface.
    var water_reflection = vec4<f32>(0.0);
    var mineral_film = 0.0;
    var water_caustic = vec3<f32>(0.0);
    var foam_scatter = 0.0;
    var wind_water = false;
    // This material role is also read by the world lighting outside the
    // optional vertex-UV block. UV-less primitives remain ordinary water.
    var formal_park = false;
    var enclosing_wall = false;
    var frozen_platform = false;
    var cave_portal = false;
    var styled_outdoor_rock = false;
    var bedding_slope = vec3<f32>(0.0);
    var source_painted = source_atlas;
    var spoon_finish = -1.0;
    var atlas_paint = false;
    var clock_face = false;
    var source_paving = false;
    var source_road = false;
    var source_fabric = false;
    var ns_floor_kind = -1.0;
    // The lighting pass also runs on primitives without vertex UVs.
    var training_floor = false;
    var town_source_paint = false;
    var town_ceramic = false;
    var town_glass = false;
    var source_glass = false;
    var luminous_glass = false;
    var city_source_window = false;
    var town_timber = false;
    var town_paint_kind = -1.0;
    var timber_pigment = 1.0;
    var pane = vec2<f32>(0.0);
    var source_stone_relief = false;
    var timber_relief_uv = vec2<f32>(0.0);
    var source_forest_floor = false;
    var ground_role = 0.0;
    var woodland_floor_light = vec3<f32>(1.0);
@if(VERTEX_UVS_A) {
    var town_kind=round((in.uv.y-1024.0)/32.0);
    var town_v=in.uv.y-(1024.0+town_kind*32.0);
    let town_slate=abs(in.uv.x)<16.0 && abs(in.uv.y-1328.0)<8.0;
    if town_slate {
        town_kind=4.0;
        town_v=in.uv.y-1328.0;
    }
    town_source_paint=town_kind>=0.0 && (town_kind<=3.0 || town_slate)
        && abs(in.uv.x)<16.0 && abs(town_v)<8.0;
    town_ceramic=town_source_paint && town_kind==0.0;
    if town_source_paint { town_paint_kind = town_kind; }
    pane=vec2<f32>(in.uv.x,in.uv.y-1152.0);
    town_glass=all(pane>=vec2<f32>(0.0)) && all(pane<=vec2<f32>(1.0));
    luminous_glass=town_glass;
    var source_pane=vec2<f32>(in.uv.x,in.uv.y-1216.0);
    let source_lamp=source_pane.y>=2.0 && source_pane.y<=3.0;
    source_pane.y-=select(0.0,2.0,source_lamp);
    source_glass=all(source_pane>=vec2<f32>(0.0)) && all(source_pane<=vec2<f32>(1.0));
    if source_glass {pane=source_pane; luminous_glass=source_lamp;}
    town_glass=town_glass || source_glass;
    let board = in.uv.y >= 1200.0 && in.uv.y < 1216.0;
    let timber = vec2<f32>(in.uv.x, in.uv.y - select(1184.0, 1200.0, board));
    town_timber=all(timber>=vec2<f32>(0.0)) && all(timber<vec2<f32>(16.0));
    timber_relief_uv=timber;
    city_source_window = in.uv.y >= 1280.0 && in.uv.y <= 1280.25;
    // Motion tags use the original model pigments; the second component
    // is packed wheel displacement, not a texture or emissive UV address.
    if in.uv.x>=86609.5 && in.uv.x<86613.5 {
        spoon_finish=round(in.uv.x-86610.0);
    }
    let fair_ride = in.uv.x >= 86499.5 && in.uv.x < 86503.5;
    let machine_rotor = abs(in.uv.x - 86710.5) < 1.0;
    clock_face = abs(in.uv.x-86800.0)<16.5 && abs(in.uv.y-85600.0)<16.5;
    let submerged = in.uv.x >= 86711.5 && in.uv.x < 86727.0;
    let lighthouse = abs(in.uv.x - 86732.0) < 2.5;
    atlas_paint = abs(in.uv.x - 86400.0) < 0.5 || abs(in.uv.x - 86702.0) < 2.5
        || fair_ride || machine_rotor || clock_face || submerged || lighthouse
        || (in.uv.x >= 86739.5 && in.uv.x < 86766.5);
    source_road=in.uv.x>=79500.0 && in.uv.x<81500.0
        && in.uv.y>=-5000.0 && in.uv.y< -2000.0;
    source_paving=(in.uv.x>=82500.0 && in.uv.x<84000.0
        && in.uv.y>=-5000.0 && in.uv.y< -2000.0) || source_road;
    source_fabric = in.uv.x >= 82000.0 && in.uv.x < 82100.0
        && in.uv.y >= 3500.0 && in.uv.y < 4000.0;
    source_painted = source_painted || (abs(in.uv.x - 86100.0) < 0.5 && abs(in.uv.y - 85000.0) < 0.5) || source_fabric || source_paving || city_source_window || abs(in.uv.x - 85000.0) < 0.5 || abs(in.uv.x - 86200.0) < 0.5 || town_source_paint || town_glass || town_timber;
    source_stone_relief=(abs(in.uv.x - 86100.0) < 0.5 || abs(in.uv.x - 85000.0) < 0.5
        || abs(in.uv.x - 86701.0) < 0.5)
        && abs(in.uv.y - 85000.0) < 0.5;
    if source_stone_relief {
        // Native dry stone and rooted sea stone retain their source pigment.
        // Continuous world coordinates weld grain across the sculpt's paint
        // seams; fine pores fade before they can shimmer at a distance.
        let rock=vec3<f32>(surface.world_position.x+terrain.water_enabled.z,
            surface.world_position.y,surface.world_position.z+terrain.water_enabled.w)
            /max(terrain.water_enabled.y,0.001);
        let pixel=max(length(world_dx),length(world_dy))/max(terrain.water_enabled.y,0.001);
        let detail=1.0-smoothstep(0.35,1.0,pixel*28.0);
        let broad=mineral_field(rock*2.6)-0.5;
        let pores=mineral_field(rock*28.0)-0.5;
        let rock_dx=world_dx/max(terrain.water_enabled.y,0.001);
        let rock_dy=world_dy/max(terrain.water_enabled.y,0.001);
        let weights_raw=pow(abs(surface.world_normal),vec3<f32>(4.0));
        let weights=weights_raw/max(dot(weights_raw,vec3<f32>(1.0)),0.0001);
        let scale=0.25;
        let across=sample_detail(painted_bedrock,painted_bedrock_sampler,
            rock.zy*scale,rock_dx.zy*scale,rock_dy.zy*scale).rgb;
        let front=sample_detail(painted_bedrock,painted_bedrock_sampler,
            rock.xy*scale,rock_dx.xy*scale,rock_dy.xy*scale).rgb;
        let crown=sample_detail(painted_bedrock,painted_bedrock_sampler,
            rock.xz*scale,rock_dx.xz*scale,rock_dy.xz*scale).rgb;
        let paint=across*weights.x+crown*weights.y+front*weights.z;
        // The original palette supplies hue and night exposure. Only the
        // painted mineral's relative value describes the weathered volume.
        let mineral=clamp(dot(paint,vec3<f32>(0.2126,0.7152,0.0722))/0.20,0.32,1.7);
        let pigment=mix(1.0,mineral,0.70)*(1.0+broad*0.12+pores*0.08*detail);
        surface.material.base_color=vec4<f32>(surface.material.base_color.rgb*pigment,
            surface.material.base_color.a);
    }
    if source_paving {
        let p=vec2<f32>(in.uv.x-select(83000.0,80000.0,source_road),-3000.0-in.uv.y);
        let footprint=max(fwidth(in.uv.x),fwidth(in.uv.y));
        let detail=1.0-smoothstep(0.6,1.5,footprint*36.0);
        let broad=town_grain(p*2.2)-0.5;
        let fine=town_grain(p*36.0)-0.5;
        var pigment=1.0+broad*0.06+fine*0.12*detail;
        if source_road {
            // Authored blank pavement stays seamless. Mineral aggregate and
            // broad wear read at the normal camera distance without a fake bond.
            let rotated=vec2<f32>(p.x*0.8-p.y*0.6,p.x*0.6+p.y*0.8);
            let wear=town_grain(rotated*0.55)-0.5;
            let aggregate=town_grain(rotated*8.0)-0.5;
            let aggregate_detail=1.0-smoothstep(0.5,1.5,footprint*8.0);
            let stone_dx=vec2<f32>(uv_dx.x*0.8+uv_dx.y*0.6,uv_dx.x*0.6-uv_dx.y*0.8)*1.25;
            let stone_dy=vec2<f32>(uv_dy.x*0.8+uv_dy.y*0.6,uv_dy.x*0.6-uv_dy.y*0.8)*1.25;
            let stone=sample_detail(painted_bedrock,painted_bedrock_sampler,
                rotated*1.25,stone_dx,stone_dy).rgb;
            let mineral=clamp(dot(stone/vec3<f32>(0.25,0.21,0.16),
                vec3<f32>(0.2126,0.7152,0.0722)),0.65,1.35);
            pigment=(1.0+wear*0.08+broad*0.04+aggregate*0.06*aggregate_detail
                +fine*0.04*detail)*mix(1.0,mineral,0.30);
        }
        surface.material.base_color=vec4<f32>(surface.material.base_color.rgb*pigment,
            surface.material.base_color.a);
    }
    let timber_footprint=max(fwidth(in.uv.x)*36.0,fwidth(in.uv.y)*0.8);
    if town_timber {
        // Grain follows the member's long axis in authored scene coordinates.
        // Fine fibers fade with pixel footprint instead of shimmering on rails.
        let detail=1.0-smoothstep(0.35,1.0,timber_footprint);
        let fiber=town_grain(timber*vec2<f32>(36.0,0.8))-0.5;
        let broad=town_grain(timber*vec2<f32>(5.0,0.25))-0.5;
        timber_pigment=1.0+fiber*0.07*detail+broad*0.025;
        if board {
            // A painted seam remains a fraction of a pixel at grazing
            // angles. Integrate its coverage instead of rasterizing two
            // thin slivers on either side of every plank.
            let width = max((abs(uv_dx.x) + abs(uv_dy.x)) * 3.0, 0.0001);
            let across = fract(timber.x * 3.0);
            let end = min(across, 1.0 - across);
            let left = clamp(0.5 + (0.036 - end) / width, 0.0, 1.0);
            let right = clamp(0.5 - (0.036 + end) / width, 0.0, 1.0);
            let gap = mix(left - right, 0.072, smoothstep(0.35, 0.75, width));
            let crisp = relief_fade(width * 2.5);
            let bevel = (1.0 - smoothstep(0.0, 0.055, abs(across - 0.076))) * crisp;
            let iron = vec2<f32>(across - 0.48, (abs(timber.y - 4.2) - 3.36) * 1.43);
            let aa = 0.5 * max(width, (abs(uv_dx.y) + abs(uv_dy.y)) * 1.43);
            let peg = (1.0 - smoothstep(0.055 - aa, 0.076 + aa, length(iron)))
                * relief_fade(aa * 5.0);
            let seam = 1.0 - gap * 0.69 + bevel * 0.16 - peg * 0.60;
            let stain = vec3<f32>(1.0) + broad * vec3<f32>(0.155, 0.178, 0.172);
            surface.material.base_color = vec4<f32>(surface.material.base_color.rgb * stain * seam,
                surface.material.base_color.a);
        }
    }
    let town_footprint=max(fwidth(in.uv.x),fwidth(in.uv.y));
    if town_source_paint {
        let p=vec2<f32>(in.uv.x,town_v);
        let detail=1.0-smoothstep(0.35,1.0,town_footprint*32.0);
        let broad=town_grain(p*2.2)-0.5;
        let fine=town_grain(p*32.0)-0.5;
        var pigment=1.0+broad*0.06+fine*0.04*detail;
        if town_kind==1.0 {pigment=1.0+broad*0.035+fine*0.06*detail;}
        if town_kind==2.0 {pigment=1.0+broad*0.035+fine*0.08*detail;}
        if town_kind==3.0 {pigment=1.0+broad*0.02+fine*0.035*detail;}
        if town_kind==4.0 {
            let cleft=town_grain(p*vec2<f32>(5.5,1.1))-0.5;
            pigment=1.0+broad*0.10+cleft*0.10+fine*0.16*detail;
        }
        surface.material.base_color=vec4<f32>(surface.material.base_color.rgb*pigment,
            surface.material.base_color.a);
    }
    source_forest_floor = in.uv.x > 75000.0 && in.uv.x < 79000.0
        && round(-in.uv.y / 10000.0) == 7.0;
    let source_planting = in.uv.x >= 78000.0 && in.uv.x < 79000.0
        && round(-in.uv.y / 10000.0) == 8.0;
    source_painted = source_painted || source_forest_floor || source_planting;
    if in.uv.x > 90000.0 {
        let kind = round(in.uv.y / 100000.0);
        enclosing_wall = kind == 2.0 || kind == 3.0 || kind == 10.0 || kind == 18.0;
        frozen_platform = kind == 7.0 || kind == 9.0;
        cave_portal = kind == 32.0 || kind == 34.0;
    }
}

    // Only enclosing rock participates. Walking planes, complete low stones,
    // authored stairs and live water retain their full geometry at all heights.
    // A walkable rock crown is the player's floor, not an occluding roof.
    // Preserve surfaces below their real support and the nearby upward cap
    // relief; otherwise the reveal removes the platform and exposes its base.
    let below_support = surface.world_position.y <= terrain.cutaway.bottom_radius.y + 0.02;
    // Only a nearly horizontal lip at the actual foot plane is support.
    // A sloping wall facet below the trainer's head is still an occluder;
    // preserving those facets leaves opaque blades inside faded rock.
    // Tohjo's low island and surrounding sculpted crown have broad relief
    // above their support. Keep that rock intact while the
    // trainer is on the upper tier; the tall walls still reveal a lower rider.
    let tohjo_crown = terrain.cave_reveal.x > 1.5;
    let crown_clearance = select(terrain.cutaway.bottom_radius.w * 0.10,
        terrain.cutaway.bottom_radius.w * 1.25, tohjo_crown);
    let supported_crown = surface.world_normal.y > select(0.85, 0.55, tohjo_crown)
        && surface.world_position.y <= terrain.cutaway.bottom_radius.y
            + crown_clearance;
@if(!VOXEL_EXTERIOR) {
    if enclosing_wall && !(below_support || supported_crown) {
        reveal_cave_player(surface.world_position, in.position.xy, false, 4.5);
    }
    // A complete ice platform can obstruct a trainer on its lower approach.
    // Reveal only the projected body aperture, retaining the platform outside
    // it and every surface at or below the authoritative supporting floor.
    if frozen_platform && !below_support {
        reveal_cave_player(surface.world_position, in.position.xy, true, 4.5);
    }
    // The doorway may stand between the camera and a trainer immediately
    // inside it. Open only the body aperture, retaining the arch silhouette,
    // the source floor, and the original shadow geometry.
    if cave_portal && !below_support {
        reveal_cave_player(surface.world_position, in.position.xy, true, 1.0);
    }
}

@if(VERTEX_UVS_A) {
    // Native outdoor canyon stone can cover the trainer in a narrow pass.
    // Open only the projected body, preserving the ridge outside that aperture
    // and every surface at or below the authoritative walking support.
    let outdoor_canyon = in.uv.x < -9000.0 && in.uv.y < -30000.0;
    if outdoor_canyon && terrain.cave_reveal.z > 0.5 && !(below_support || supported_crown) {
        reveal_player(surface.world_position, in.position.xy, true, 1.5, true);
    }
}
    // A flat transparent shadow can disappear beneath the retained terrain.
    // Apply contact occlusion to the supporting floor itself and to grass roots.
    // World-space feet/footprint come from the presented neutral body; zero
    // radii leave the overworld and absent/fainted actors unchanged.
    var contact_grass = false;
@if(VERTEX_UVS_A) {
    contact_grass = abs(in.uv.x - 84000.0) < 0.5;
}
    if contact_grass || surface.world_normal.y > 0.65 {
        for (var actor = 0u; actor < 2u; actor = actor + 1u) {
            let contact = terrain.battle_grass_contact[actor];
            let shape = terrain.battle_contact_shape[actor];
            if contact.w > 0.0 && all(shape.zw > vec2<f32>(0.0)) {
                let delta = surface.world_position.xz - contact.xz;
                let local = vec2<f32>(dot(delta, shape.xy), dot(delta, vec2<f32>(-shape.y, shape.x)));
                let distance = length(local / max(shape.zw, vec2<f32>(0.04)));
                let radial = 1.0 - smoothstep(0.20, 1.20, distance);
                let height = surface.world_position.y - contact.y;
                let floor_band = 1.0 - smoothstep(0.015, 0.12, abs(height));
                let root_band = (1.0 - smoothstep(0.04, 0.35, max(height, 0.0)))
                    * smoothstep(-0.08, -0.01, height);
                let support = select(floor_band, root_band, contact_grass);
                surface.material.base_color = vec4<f32>(surface.material.base_color.rgb
                    * (1.0 - 0.55 * radial * support), surface.material.base_color.a);
            }
        }
    }
    // Retain the real route foliage while opening a camera aperture around
    // both complete battlers. Only explicitly tagged native grass participates;
    // floors, architecture and the overworld (zero radii) remain untouched.
@if(VERTEX_UVS_A) {
    // Material tags travel through perspective interpolation. Match the
    // neighboring painted-material tolerance rather than requiring exact bits.
    if abs(in.uv.x - 84000.0) < 0.5 {
        let grass_view = mesh_view_bindings::view.view_from_world * surface.world_position;
        for (var actor = 0u; actor < 2u; actor = actor + 1u) {
            let clearance = terrain.battle_clearance[actor];
            if clearance.w > 0.0 {
                let center_view = mesh_view_bindings::view.view_from_world * vec4<f32>(clearance.xyz, 1.0);
                let shape = terrain.battle_clearance_shape[actor];
                let depth = select(clearance.w, shape.z, shape.z > 0.0);
                // Foreground grass is invisible during battle. Small PokÃ©mon
                // must stay completely clear; source grass behind them remains.
                if grass_view.z > center_view.z - depth {
                    discard;
                }
            }
        }
    }
}
@if(VOXEL_SOURCE_ALPHA_CUTOFF) {
    if terrain.cutaway.fade.w > 0.0 && surface.material.base_color.a < terrain.cutaway.fade.w { discard; }
}
    // A crown contains many overlapping leaves. Multiplying every
    // leaf's alpha makes even a faded crown opaque after enough layers. Share
    // one screen-stable coverage decision across those layers instead; retain
    // the original cutout and every leaf, without changing the shadow pass.
    // Positive W retains a source alpha cutoff; negative W enables coverage
    // for solid palette needles without inventing an alpha cutout.
    var masked_cutaway = terrain.cutaway.fade.w != 0.0 && terrain.cutaway.fade.x > 0.0;
    var group_opacity = 1.0 - terrain.cutaway.fade.x;
@if(VOXEL_SMOOTH_DEPTH_FADE) {
    // Native alpha cutouts still reject their transparent texels above, but
    // must not turn a smooth linked caption back into whole-object stipple.
    masked_cutaway = false;
    // Authored buildings and source furniture carry their blocked body capsule.
    // Keep the same clear aperture as the coverage path. Other layered
    // alpha keeps a zero capsule radius.
    if terrain.cutaway.fade.x > 0.0 {
        reveal_player(surface.world_position, in.position.xy, true, 2.0, false);
        // Outdoor shops have separately paved foundations. Their lowest
        // stones include a closed bottom face which would cover that paving
        // if we restored the shop below the player's shoes. Fade the whole
        // obstruction together, including its glass, trim and underside.
        if terrain.sun_plane.z > 0.0 && terrain.cutaway.bottom_radius.w > 0.0 {
            group_opacity = 1.0 - smoothstep(0.0, 0.82, terrain.cutaway.fade.x);
            if group_opacity <= 0.001 { discard; }
        }
    }
}
@if(VOXEL_COVERAGE_FADE) {
    if masked_cutaway {
        let coverage = fract(52.9829189 * fract(dot(floor(in.position.xy), vec2<f32>(0.06711056, 0.00583715))));
        if terrain.sun_plane.z > 0.0 && terrain.cutaway.bottom_radius.w > 0.0 {
            // A blocking roof at the near plane can fill the entire view
            // in a narrow street. Lower the cut across the whole obstructing
            // building to its plinth, keeping the footprint legible. Use
            // the group fade so linked trim opens and closes with its walls.
            let foliage = terrain.cutaway.fade.w < -1.5;
            let opening = smoothstep(0.0, 0.82, terrain.cutaway.fade.x);
            if foliage {
                // Only a tree selected by the visibility test receives
                // this material. Dissolve its crown as one silhouette so
                // an upper branch cannot hang above a circular cutout.
                // Keep the planted base visible as a navigation cue.
                let foot = terrain.cutaway.bottom_radius;
                let rise = (surface.world_position.y - foot.y) / foot.w;
                if coverage < opening * smoothstep(0.25, 0.55, rise) { discard; }
            } else {
                let foot = terrain.cutaway.bottom_radius;
                let height = (surface.world_position.y - foot.y) / foot.w;
                // The lowest wall course also has a full-width bottom cap.
                // Finish the cut just below grade so the independent paving
                // is visible instead of a flat cross section of the building.
                let sill = 24.0 * (1.0 - opening);
                if coverage < opening * smoothstep(sill - 0.15, sill, height) { discard; }
            }
            // Keep the body clear during the transition as well.
            let size = mix(1.12, select(2.15, 2.55, foliage), opening);
            let body = player_reveal_strength(surface.world_position, true, size, false, false);
            if coverage < smoothstep(0.20, 0.40, body) { discard; }
        } else if terrain.cutaway.fade.w < -1.5 && terrain.cutaway.bottom_radius.w > 0.0 {
            // A blocking trunk must not dissolve its crown into the skybox.
            // Open only the real body and a soft surrounding shoulder; leaves
            // above or beside it retain their complete volume and depth.
            // Actual view depth selects foliage blockers, including a leaning
            // crown whose planted foot remains behind the player.
            let body = player_reveal_strength(surface.world_position, true, 2.0, false, false);
            let shoulder = player_reveal_strength(surface.world_position, true, 4.0, false, false);
            if coverage < max(body, shoulder * terrain.cutaway.fade.x) { discard; }
        } else {
            // Buildings retain their whole silhouette and existing body hole.
            // Camera-plane walls keep their own cutaway policy.
            reveal_player(surface.world_position, in.position.xy, true, 2.0, false);
            if coverage < terrain.cutaway.fade.x { discard; }
        }
    }
}
    surface.material.base_color = alpha_discard(surface.material.flags, surface.material.alpha_cutoff, surface.material.base_color);
@if(PREPASS_PIPELINE) {
    // The custom unlit paint still has geometry. Store its normal after the
    // exact same source mask, stochastic fade and camera-aperture decisions;
    // otherwise SSAO shades invisible cards and fills the opened cave view.
    var out: FragmentOutput;
    out.normal = vec4<f32>(surface.N * 0.5 + vec3<f32>(0.5), 1.0);
@if(UNCLIPPED_DEPTH_ORTHO_EMULATION)
    out.frag_depth = in.unclipped_depth;
@if(MOTION_VECTOR_PREPASS)
    out.motion_vector = calculate_motion_vector(in.world_position, in.previous_world_position);
    return out;
}
@else {
    // The mask is derived from proven source animation slots in the owned
    // atlas. Its authenticated phase drives continuous map-space ripples;
    // waterfall detail follows those same live frames.
    // Untagged paint, geometry, alpha and encounter cues remain unchanged.
@if(VERTEX_UVS_A) {
    // Verified outdoor floors use one existing material-texture read. The
    // coordinates are authored map cells: neither scrolling nor orbit can
    // drag the roughness across the ground. Accents never carry this tag.
    if ((in.uv.x > 65000.0 && in.uv.x < 69000.0)
        || (in.uv.x > 75000.0 && in.uv.x < 79000.0)) && in.uv.y < -55000.0 {
        let role = round(-in.uv.y / 10000.0);
        ground_role = role;
        let map = vec2<f32>(in.uv.x - select(66000.0, 76000.0, in.uv.x > 75000.0),
            in.uv.y + role * 10000.0);
        let grain_scale = select(2.0, 6.0, role == 7.0);
        let grain = sample_detail(painted_bedrock, painted_bedrock_sampler, map / grain_scale,
            uv_dx / grain_scale, uv_dy / grain_scale).rgb;
        let pigment = clamp(grain / vec3<f32>(0.25, 0.21, 0.16), vec3<f32>(0.4), vec3<f32>(1.6));
        let tone = dot(pigment, vec3<f32>(0.2126, 0.7152, 0.0722));
        var craft = ground_grain(tone, role == 6.0 || role == 11.0);
        if role == 7.0 {
            if source_forest_floor {
                // Live pigment already contains the forest's source palette;
                // retain grain relief without adding brown/green paint.
                craft = vec3<f32>(mix(0.85, 1.07, smoothstep(0.45, 1.5, tone)));
            } else {
            // Deep humus and bright moss form contiguous material patches.
            // A broad green shoulder survives the forest's cool source light.
            let moss = smoothstep(0.72, 1.32, pigment.g);
            craft = mix(vec3<f32>(0.62, 0.64, 0.67), vec3<f32>(0.65, 0.87, 0.83), moss);
            // Broad filtered warmth separates clearings from cool humus. The
            // retained grain supplies this field without another texture read.
            woodland_floor_light = mix(vec3<f32>(0.78, 0.88, 0.90),
                vec3<f32>(1.08, 1.03, 0.92), smoothstep(0.85, 1.30, tone));
            }
        } else if role == 8.0 {
            craft = mix(vec3<f32>(0.85), vec3<f32>(1.10), smoothstep(0.45, 1.5, tone));
        }
        let turf = role == 7.0 || role == 9.0;
        if terrain.sun_plane.z > 0.0 && (turf || role == 6.0 || role == 11.0) {
            let site = surface.world_position.xz * terrain.sun_plane.z + terrain.sun_plane.xy;
            let footprint = max(length(world_dx), length(world_dy)) * terrain.sun_plane.z;
            let wash = field_pigment(site, footprint, turf);
            // Preserve the cool lightness of frost and the painted woodland bed.
            let pale = smoothstep(0.29, 0.53, surface.material.base_color.b);
            let amount = select(1.0, 0.53, role == 7.0) * (1.0 - 0.77 * pale);
            craft *= mix(vec3<f32>(1.0), wash, amount);
        }
        surface.material.base_color = vec4<f32>(surface.material.base_color.rgb * craft,
            surface.material.base_color.a);
        let shore = role == 10.0 || role == 11.0;
        if terrain.sun_plane.z > 0.0 && (shore || turf || role == 6.0) {
            // Clip the earth to the fitted slope. Level decks, planting
            // beds and the crest of a walk stay in their source colors.
            let upright = abs(surface.world_normal.y);
            if upright < 0.90 {
                let unit = terrain.sun_plane.z;
                let p = surface.world_position.xyz * unit
                    + vec3<f32>(terrain.sun_plane.x, 0.0, terrain.sun_plane.y);
                let base = surface.material.base_color.rgb;
                let frost = smoothstep(0.32, 0.57, base.b);
                let bank = earthen_bank(p, world_dx * unit, world_dy * unit, frost);
                let bare = 1.0 - smoothstep(0.34, 0.90, upright);
                surface.material.base_color = vec4<f32>(mix(base, bank.pigment, bare),
                    surface.material.base_color.a);
                styled_outdoor_rock = true;
                bedding_slope = bank.slope * bare;
            }
        } else if shore {
            // These roles belong solely to authenticated shoreline caps.
            // Terrace fitting can expose a cap as a steep face: use mineral
            // paint there, while retaining the original gentle-bank finish.
            let exposed = 1.0-smoothstep(0.60,0.84,abs(surface.world_normal.y));
            let rock = vec3<f32>(map.x*8.0,surface.world_position.y,map.y*8.0);
            let rock_dx = vec3<f32>(uv_dx.x*8.0,world_dx.y,uv_dx.y*8.0);
            let rock_dy = vec3<f32>(uv_dy.x*8.0,world_dy.y,uv_dy.y*8.0);
            let raw_weights = pow(abs(surface.world_normal),vec3<f32>(2.0));
            let weights = raw_weights/max(dot(raw_weights,vec3<f32>(1.0)),0.0001);
            let stone_x = sample_detail(painted_stone,painted_stone_sampler,
                rock.zy/128.0,rock_dx.zy/128.0,rock_dy.zy/128.0).rgb;
            let stone_y = sample_detail(painted_stone,painted_stone_sampler,
                rock.xz/128.0,rock_dx.xz/128.0,rock_dy.xz/128.0).rgb;
            let stone_z = sample_detail(painted_stone,painted_stone_sampler,
                rock.xy/128.0,rock_dx.xy/128.0,rock_dy.xy/128.0).rgb;
            let stone = stone_x*weights.x+stone_y*weights.y+stone_z*weights.z;
            // Use the stone's relief without transferring its ochre palette
            // into every coast. A restrained earth-brown base joins bare rock.
            let stone_tone = dot(stone,vec3<f32>(0.2126,0.7152,0.0722))/0.2583;
            let mineral = vec3<f32>(0.33,0.26,0.18)*mix(1.0,stone_tone,0.55);
            surface.material.base_color = vec4<f32>(mix(surface.material.base_color.rgb,
                mineral,exposed),surface.material.base_color.a);
        }
    }
    if clock_face && dot(terrain.clock_hands.xy,terrain.clock_hands.xy)>0.5 {
        let q=in.uv-vec2<f32>(86800.0,85600.0);
        let aa=clamp(max(length(uv_dx),length(uv_dy))*0.5,0.08,1.95);
        let hour=ns_hand(q,terrain.clock_hands.xy,9.33,1.014,aa);
        let minute=ns_hand(q,terrain.clock_hands.zw,12.38,0.734,aa);
        let shade=mix(vec3<f32>(1.),vec3<f32>(0.019,0.068,0.097),max(hour,minute));
        surface.material.base_color=vec4<f32>(surface.material.base_color.rgb*shade,surface.material.base_color.a);
    }
@if(!VOXEL_EXTERIOR) {
    // High-resolution Northstar floor material charts are authored from
    // exact source glyph footprints, and never alter a height or a warp.
    let ns_floor = in.uv.x>=84050.0 && in.uv.x<84900.0
        && in.uv.y>=10000.0 && in.uv.y<58128.0;
    if ns_floor {
        let k=floor((in.uv.y-10000.0)/1024.0);
        ns_floor_kind = k;
        let p=vec2<f32>(in.uv.x-84050.0,in.uv.y-10000.0-k*1024.0);
        let aa=clamp(max(length(uv_dx),length(uv_dy))*0.55,0.035,2.0);
        let pigment=ns_floor_color(p,k,aa);
        surface.material.base_color=vec4<f32>(surface.material.base_color.rgb*pigment,surface.material.base_color.a);
    }
    // Native indoor drill courts. Separate positive UV range; existing
    // shoreline coordinates occupy this x range only at negative y.
    training_floor=in.uv.x>=88100.0 && in.uv.x<88400.0 && in.uv.y>=51000.0 && in.uv.y<53048.0;
    if training_floor {
        let k=floor((in.uv.y-51000.0)/512.0);
        let p=vec2<f32>(in.uv.x-88100.0,in.uv.y-51000.0-k*512.0);
        let aa=clamp(max(length(uv_dx),length(uv_dy))*0.55,0.035,2.0);
        let pigment=training_court(p,k,aa);
        surface.material.base_color=vec4<f32>(surface.material.base_color.rgb*pigment,surface.material.base_color.a);
    }
}
    // Reserved source-guarded room finishes and live entry cloth, separate from atlas UVs,
    // live water, fountain threads and the rock material coordinate ranges.
    let room_paint = in.uv.x >= 80000.0 && in.uv.x < 81000.0
        && in.uv.y >= 1000.0 && in.uv.y < 3000.0;
    let room_prop = in.uv.x >= 82000.0 && in.uv.x < 82100.0
        && ((in.uv.y >= 1000.0 && in.uv.y < 3000.0) || source_fabric);
    if room_prop {
        let fabric = in.uv.y >= 2500.0;
        let enamel = in.uv.y >= 2000.0 && !fabric;
        let side_mat = source_fabric && in.uv.y >= 3700.0;
        let fabric_origin = select(3500.0,3700.0,side_mat);
        let origin = select(select(select(1000.0,2000.0,enamel),2500.0,fabric),fabric_origin,source_fabric);
        let map = in.uv - vec2<f32>(82000.0, origin);
        let height = surface.world_position.y;
        let cloud = mineral_field(vec3<f32>(map.x * 0.24,height * 0.15,map.y * 0.24));
        var pigment = 0.97 + cloud * 0.055;
        if fabric {
            let phase = map * 4.0;
            let resolved = vec2<f32>(1.0) - smoothstep(vec2<f32>(0.5),vec2<f32>(2.5),fwidth(phase));
            let warp = pow(0.5 + 0.5*sin(phase.x),6.0)*resolved.x;
            let weft = pow(0.5 + 0.5*sin(phase.y),6.0)*resolved.y;
            pigment = 1.02 - (warp + weft) * 0.085;
            if source_fabric {
                // Broad diagonal twill remains legible when individual
                // threads fall below a pixel. All cells share mat-local
                // coordinates, so neither weave nor binding repeats at seams.
                let diagonal=vec2<f32>(map.x+map.y,map.x-map.y)*1.25;
                let resolved_twill=vec2<f32>(1.0)-smoothstep(vec2<f32>(0.5),
                    vec2<f32>(2.0),fwidth(diagonal));
                let twill=sin(diagonal.x)*sin(diagonal.y)*resolved_twill.x*resolved_twill.y;
                pigment=0.92+twill*0.16-(warp+weft)*0.065;
                let extent=select(vec2<f32>(32.0,16.0),vec2<f32>(16.0,32.0),side_mat);
                let nearest=min(map,extent-map);
                let edge=min(nearest.x,nearest.y);
                let binding=1.0-smoothstep(0.45,0.9,edge);
                pigment*=1.0-binding*0.30;
                let along=select(map.x,map.y,nearest.x<nearest.y);
                let stitch_phase=along*5.0;
                let stitch=pow(0.5+0.5*sin(stitch_phase),5.0)
                    *(1.0-smoothstep(0.5,2.0,fwidth(stitch_phase)));
                let seam=1.0-smoothstep(0.08,0.20,abs(edge-0.38));
                pigment+=stitch*seam*0.22;
            }
        } else if !enamel {
            let phase = (map.x + map.y) * 1.6 + cloud * 1.4;
            let resolved = 1.0 - smoothstep(0.4,2.5,fwidth(phase));
            pigment = 1.03 - pow(0.5 + 0.5*sin(phase),8.0)*0.20*resolved;
        }
        surface.material.base_color = vec4<f32>(surface.material.base_color.rgb*pigment,
            surface.material.base_color.a);
    }
    if room_paint {
        let timber = in.uv.y >= 2000.0;
        let map = in.uv - vec2<f32>(80000.0, select(1000.0, 2000.0, timber));
        var pigment = 1.0;
        if timber {
            // Long, gently wandering grain runs along the authored boards.
            // Derivative filtering fades fine lines before they can shimmer.
            let bend = mineral_field(vec3<f32>(map.x * 0.045, map.y * 0.08, 2.7));
            let phase = map.y * 1.4 + bend * 1.2;
            let resolved = 1.0 - smoothstep(0.4, 2.5, fwidth(phase));
            let grain = pow(0.5 + 0.5 * sin(phase), 8.0) * resolved;
            pigment = 1.03 - grain * 0.22
                + (mineral_field(vec3<f32>(map * 0.32, 4.1)) - 0.5) * 0.09;
        } else {
            // Glazed honey-colored ceramic: soft pigment pooling and small
            // kiln speckles, without dirt, moving noise or a plastic flat fill.
            let glaze = mineral_field(vec3<f32>(map * 0.22, 9.2));
            let speckle = mineral_field(vec3<f32>(map * 1.7, 5.6));
            let firing = mineral_hash(vec3<f32>(floor(map / 8.0), 17.0));
            pigment = 0.84 + glaze * 0.22 + (speckle - 0.5) * 0.08
                + (firing - 0.5) * 0.055;
            // Amber pigment collects unevenly in the fired glaze. Color
            // variation stays registered to the room rather than the camera.
            let pooling = (1.0 - glaze) * 0.10;
            surface.material.base_color = vec4<f32>(
                surface.material.base_color.rgb * vec3<f32>(1.0, 1.0 - pooling, 1.0 - pooling * 1.5),
                surface.material.base_color.a);
        }
        surface.material.base_color = vec4<f32>(surface.material.base_color.rgb * pigment,
            surface.material.base_color.a);
    }
    // Water material ownership comes from the two verified native basins
    // after terrain fitting. Explicitly skip the generic sampled atlas mask.
    formal_park = in.uv.x > 54040.0 && in.uv.x < 54075.0
        && in.uv.y > -53995.0 && in.uv.y < -53935.0;
    let park_water = in.uv.x > 40000.0 && in.uv.x < 60000.0 && in.uv.y < -40000.0;
    if formal_park {
        let map = in.uv - vec2<f32>(54000.0,-54000.0);
        let distance = formal_pool_edge(map);
        let elapsed = (mesh_view_bindings::globals.time-terrain.water_phase.x+3600.0)%3600.0;
        let blend = clamp(elapsed/max(terrain.water_phase.y,0.001),0.0,1.0);
        let phase = mix(terrain.water_motion.y,terrain.water_motion.x,blend);
        let pixel=max(length(uv_dx),length(uv_dy));
        // Crossed, filtered capillary ripples share the native water clock.
        // The pattern is continuous over every projected source cell.
        let ripple0=lake_wavelet(map,vec2<f32>(0.940,0.342),1.75,-phase*2.0,47.1,pixel);
        let ripple1=lake_wavelet(map,vec2<f32>(-0.447,0.894),2.65,phase*3.0,83.9,pixel);
        let damping=smoothstep(0.02,0.95,distance);
        let rain=rain_ripple(map,phase,pixel);
        let flow=(ripple0.yz+ripple1.yz*0.67)*0.15*damping+rain.xy*damping*0.084;
        water_normal=normalize(vec3<f32>(-flow.x,1.0,-flow.y));
        let fresnel=0.025+0.975*pow(1.0-clamp(dot(water_normal,surface.V),0.0,1.0),5.0);
        // In sheltered shallow water the pale limestone bed is visible
        // near the physical bank and attenuates gradually under more liquid,
        // not a flat teal sheet or a thin painted border.
        let depth=0.12+1.16*smoothstep(0.0,3.9,distance);
        let refracted=refract(-surface.V,water_normal,0.75);
        let optical_depth=depth/max(abs(refracted.y),0.56);
        let bed_point=map+refracted.xz*min(optical_depth,1.9);
        let stone=mineral_field(vec3<f32>(bed_point*0.70,17.3));
        let grain=mineral_field(vec3<f32>(bed_point*4.1,8.7))*(1.0-smoothstep(0.12,0.52,pixel));
        let substrate=mix(vec3<f32>(0.20,0.30,0.28),vec3<f32>(0.39,0.42,0.31),stone)
            *(0.96+grain*0.08);
        let transmission=exp(-optical_depth*vec3<f32>(2.60,1.15,0.70));
        let body=vec3<f32>(0.017,0.100,0.168);
        let pigment=mix(body,substrate,transmission)*(0.99+0.047*ripple0.x);
        let resolved=1.0-smoothstep(0.10,0.45,pixel);
        let caustic=pow(max(0.0,1.0-abs(ripple0.x+ripple1.x)*2.8),5.0)
            *0.085*exp(-optical_depth*1.85)*resolved;
        let meniscus=(1.0-smoothstep(0.0,0.19,distance))*0.05;
        // A broken, small-scale sky sheen follows actual slope/phase.
        // No constant glint term or foamy ocean swells in the garden.
        let crest=smoothstep(0.14,0.62,ripple0.x*0.68+ripple1.x*0.45);
        let glint=crest*damping*resolved;
        surface.material.base_color=vec4<f32>(pigment+vec3<f32>(0.15,0.25,0.26)*meniscus,1.0);
        water_caustic=vec3<f32>(0.42,0.54,0.45)*caustic;
        water_reflection=vec4<f32>(fresnel,glint,0.67,1.0);
        source_painted=true;
    } else if abs(in.uv.x-58000.0)<800.0 && abs(in.uv.y+58000.0)<800.0 {
        // Only the verified North Bell hull emits this maritime material.
        // The house atlas's painted freshwater is not a wall, snow tile, or
        // inland ice. Continue independently directed capillary wavelets over
        // the entire open lake, without fetching a fictitious local mask.
        let map = in.uv - vec2<f32>(58000.0,-58000.0);
        let phase = mesh_view_bindings::globals.time * 0.55;
        let pixel=max(length(uv_dx),length(uv_dy));
        let swell=lake_wavelet(map,vec2<f32>(0.940,0.342),0.91,-phase,23.7,pixel);
        let chop0=lake_wavelet(map,vec2<f32>(0.781,-0.625),3.65,-phase*2.0,47.1,pixel);
        let chop1=lake_wavelet(map,vec2<f32>(0.242,0.970),6.20,phase*3.0,83.9,pixel);
        let slope=(swell.yz*0.18+chop0.yz*0.40+chop1.yz*0.27)*0.16;
        water_normal=normalize(vec3<f32>(-slope.x,1.0,-slope.y));
        let facing=clamp(dot(water_normal,surface.V),0.0,1.0);
        let fresnel=0.025+0.975*pow(1.0-facing,5.0);
        let body=vec3<f32>(0.018,0.083,0.146)*(0.98+swell.x*0.075);
        let crest=smoothstep(0.40,0.77,chop0.x*0.68+chop1.x*0.35);
        let resolved=1.0-smoothstep(0.09,0.45,pixel);
        let glint=crest*resolved*0.72;
        surface.material.base_color=vec4<f32>(body+vec3<f32>(0.04,0.09,0.13)*glint,1.0);
        wind_water=true;
        water_reflection=vec4<f32>(fresnel,glint,0.82,1.0);
        source_painted=true;
    } else if park_water {
        let map = in.uv - vec2<f32>(50000.0, -50000.0);
        let optics = pool_optics(map, 1.8, 1.8,
            vec3<f32>(0.025, 0.12, 0.16), vec3<f32>(0.085, 0.32, 0.34),
            vec3<f32>(0.40, 0.65, 0.61), vec4<f32>(1.1, 0.12, 0.0, 0.25), surface.V);
        water_normal = optics.normal;
        water_reflection = vec4<f32>(optics.fresnel, optics.glint, 0.25, 1.0);
        surface.material.base_color = vec4<f32>(optics.color, surface.material.base_color.a);
    }
    let fountain_bowl = in.uv.x > 60990.0 && in.uv.x < 61010.0
        && in.uv.y > -61010.0 && in.uv.y < -60990.0;
    let fountain_pool = in.uv.x > 61900.0 && in.uv.x < 62100.0
        && in.uv.y > -62100.0 && in.uv.y < -61900.0;
    let fountain_stone = in.uv.x > 62990.0 && in.uv.x < 63010.0
        && in.uv.y > -63010.0 && in.uv.y < -62990.0;
    let fountain_stream = in.uv.x >= 70000.0 && in.uv.x < 70020.0;
    if fountain_stone {
        let local = in.uv - vec2<f32>(63000.0, -63000.0);
        let cloud = mineral_field(vec3<f32>(local*3.2, surface.world_position.y*0.35));
        let grain = mineral_field(vec3<f32>(local*31.0, surface.world_position.y*2.0));
        // Quiet limestone grain leaves the carved curves and thin lip legible.
        let pigment = 0.95 + cloud*0.08 + (grain-0.5)*0.055;
        surface.material.base_color = vec4<f32>(surface.material.base_color.rgb*pigment, 1.0);
    }
    if fountain_bowl || fountain_pool {
        let origin = select(vec2<f32>(62000.0,-62000.0),
            vec2<f32>(61000.0,-61000.0), fountain_bowl);
        let local = in.uv-origin;
        let map = (surface.world_position.xz+terrain.water_enabled.zw)
            / max(terrain.water_enabled.y,0.001);
        let distances = shore_distances(map);
        let depth = select(distances.y,0.4,fountain_bowl);
        let edge = select(distances.x,0.7,fountain_bowl);
        let elapsed = (mesh_view_bindings::globals.time-terrain.water_phase.x+3600.0)%3600.0;
        let blend = clamp(elapsed/max(terrain.water_phase.y,0.001),0.0,1.0);
        // A freestanding basin in a dry room has no map water frames.
        // Follow the jet clock there, with one cycle every eight seconds.
        let phase = select(mix(terrain.water_motion.y,terrain.water_motion.x,blend),
            (mesh_view_bindings::globals.time % 8.0) * 0.78539816,
            fountain_bowl && terrain.water_enabled.x == 0.0);
        let pixel = max(length(uv_dx),length(uv_dy));
        // These coordinates belong to the basin. A river current on the
        // surrounding map must not run through the fountain.
        let optics = rippled_pool_optics(local, Stream(), 1.0, edge, depth, phase, pixel, blend,
            vec3<f32>(0.025,0.14,0.19),vec3<f32>(0.15,0.39,0.36),
            vec3<f32>(0.62,0.78,0.72),vec4<f32>(1.2,0.12,0.0,0.28),surface.V);
        let radius = max(length(local),0.001);
        let direction = local/radius;
        let angle = atan2(local.y,local.x);
        let frequency = select(9.0,22.0,fountain_bowl);
        let resolved = 1.0-smoothstep(0.45,1.5,pixel*frequency);
        let arc = 0.22+0.78*smoothstep(0.25,0.75,
            0.5+0.5*sin(angle*5.0+radius*2.3+sin(phase)));
        let envelope = select(smoothstep(0.65,1.3,radius)
            *(1.0-smoothstep(1.6,3.6,radius))*arc,
            exp(-radius*2.0),fountain_bowl)*smoothstep(0.02,0.5,edge);
        let warp = sin(angle*3.0+local.x*1.4)*0.10+sin(local.y*2.1)*0.06;
        let wave = (radius+warp)*frequency-phase*6.0;
        let slope = direction*cos(wave)*envelope*0.035*resolved;
        water_normal = normalize(optics.normal+vec3<f32>(-slope.x,0.0,-slope.y));
        let facing = clamp(dot(water_normal,surface.V),0.0,1.0);
        let fresnel = 0.025+0.975*pow(1.0-facing,5.0);
        let ripple = pow(max(sin(wave),0.0),12.0)*envelope*resolved;
        surface.material.base_color = vec4<f32>(optics.color
            +vec3<f32>(0.025,0.05,0.045)*ripple,1.0);
        wind_water = !fountain_bowl;
        water_reflection = vec4<f32>(fresnel,optics.glint,0.42,1.0);
        water_caustic = vec3<f32>(0.18,0.29,0.23)*optics.caustic;
    }
    // Glints flow along the curved thread instead of pulsing the whole bowl.
    if fountain_stream {
        let phase = (in.uv.x - 70000.0) * 0.73;
        let flow = sin(in.uv.y * 28.0 - mesh_view_bindings::globals.time * 7.0 + phase);
        let glint = smoothstep(0.5, 0.98, flow);
        let facing = pow(1.0-abs(dot(surface.world_normal,surface.V)),3.0);
        surface.material.base_color = vec4<f32>(mix(surface.material.base_color.rgb,
            vec3<f32>(0.82,0.94,0.92),clamp(glint*0.70+facing*0.36,0.0,0.9)),1.0);
    }
    // Only original outdoor stone emits these negative coordinate tags.
    // Decode authored map coordinates so scrolling cannot slide the grain.
    // Atlas UVs and all other solid surfaces remain outside this branch.
    let shoreline = in.uv.x > 87000.0 && in.uv.x < 90000.0 && in.uv.y < -10000.0;
    // Native banks already carry their live atlas palette. Keep fixed-color
    // terrace lips/stairs in the original band with their existing lighting.
    let source_shoreline = shoreline && in.uv.y < -65000.0;
    source_painted = source_painted || source_shoreline;
    if in.uv.x < -9000.0 || shoreline {
        // Mountain material belongs to mountain geometry. A shoreline's
        // source paint must not promote every bank into the canyon finish.
        let canyon = in.uv.y < -30000.0 && !shoreline;
        let winter = in.uv.y < -70000.0 && !shoreline;
        let volcanic = in.uv.y < -50000.0 && !shoreline && !winter;
        let tag = select(select(select(20000.0, 40000.0, canyon), 60000.0, volcanic), 80000.0, winter);
        // Retain the original projection and player aperture on regional walls.
        let band = select(0.0, floor(-in.uv.x / 100000.0), canyon && !volcanic);
        let retaining = band == 1.0;
        let iron_shelf = band == 2.0 || band == 4.0;
        let promenade = band == 3.0;
        let mine_face = band == 4.0;
        let mineral_shift = band * 100000.0;
        let mineral_u = in.uv.x + mineral_shift;
        let rock = select(vec3<f32>(-mineral_u - 10000.0, surface.world_position.y, -in.uv.y - tag),
            vec3<f32>((in.uv.x - 88000.0) * 8.0, surface.world_position.y, (-in.uv.y - select(20000.0, 70000.0, source_shoreline)) * 8.0), shoreline);
        let rock_dx = select(vec3<f32>(-uv_dx.x, world_dx.y, -uv_dx.y), vec3<f32>(uv_dx.x * 8.0, world_dx.y, -uv_dx.y * 8.0), shoreline);
        let rock_dy = select(vec3<f32>(-uv_dy.x, world_dy.y, -uv_dy.y), vec3<f32>(uv_dy.x * 8.0, world_dy.y, -uv_dy.y * 8.0), shoreline);
        // Triplanar map-space projection keeps sediment horizontal on both
        // wall directions and avoids stretched cliff caps at camera rotations.
        let weights_raw = pow(abs(surface.world_normal),
            vec3<f32>(select(2.0, 4.0, canyon && !volcanic)));
        let weights = weights_raw / max(dot(weights_raw, vec3<f32>(1.0)), 0.0001);
        let scale = 1.0 / 128.0;
        let x_layer = sample_detail(painted_stone, painted_stone_sampler, rock.zy * scale, rock_dx.zy * scale, rock_dy.zy * scale).rgb;
        let z_layer = sample_detail(painted_stone, painted_stone_sampler, rock.xy * scale, rock_dx.xy * scale, rock_dy.xy * scale).rgb;
        let y_layer = sample_detail(painted_stone, painted_stone_sampler, rock.xz * scale, rock_dx.xz * scale, rock_dy.xz * scale).rgb;
        var finished_rock: vec3<f32>;
        if canyon && !volcanic {
            styled_outdoor_rock = true;
            let base = surface.material.base_color.rgb;
            let value = select(dot(base / vec3<f32>(0.35, 0.245, 0.12),
                vec3<f32>(0.2126, 0.7152, 0.0722)), base.r, winter);
            let kind = select(0.0, 4.0 * base.b, winter);
            let deposit = select(0.0, base.g, winter);
            // Red above white carries the material crossing a level join.
            // The green channel already tells us whether the cap is snowed in.
            let crust = select(0.0, max(value - 1.0, 0.0), winter && kind > 0.0);
            let drift = crust * smoothstep(0.0, 0.42, deposit);
            let dust = crust - drift;
            let paint = x_layer * weights.x + y_layer * weights.y + z_layer * weights.z;
            let chips = clamp(0.68 + dot(paint, vec3<f32>(0.20, 0.67, 0.07)), 0.73, 1.30);
            let unit = 32.0 / max(terrain.water_enabled.y, 0.001);
            var stone = cliff_finish(rock * unit, rock_dx * unit, rock_dy * unit,
                surface.world_normal, kind, deposit, dust, chips, iron_shelf, mine_face);
            if retaining {
                stone = retaining_stone(stone, rock * unit, rock_dx * unit, rock_dy * unit,
                    surface.world_normal, max(0.0, deposit));
            }
            if promenade {
                stone = terrace_paving(stone, rock * unit, rock_dx * unit, rock_dy * unit,
                    max(0.0, deposit));
            }
            // Preserve dark tunnel interiors and the sculpt's contact shade.
            finished_rock = stone.pigment * min(1.0, value * 1.65);
            bedding_slope = stone.slope;
            // Continue the trail or tufted soil across the final handspan
            // of the rock. At contact it has the same field coordinates,
            // diffuse ink and light response as the adjoining ground.
            let grass_edge = max(-deposit, 0.0);
            let contact = smoothstep(0.42, 0.93, max(grass_edge, crust))
                * smoothstep(0.62, 0.94, surface.world_normal.y);
            if contact > 0.0 && terrain.sun_plane.z > 0.0 && !promenade && !retaining {
                let site = surface.world_position.xz * terrain.sun_plane.z + terrain.sun_plane.xy;
                let footprint = max(length(world_dx), length(world_dy)) * terrain.sun_plane.z;
                let grass = grass_edge > dust;
                let grade = smoothstep(-0.66, 0.42, dust - grass_edge);
                let soil = mix(vec3<f32>(0.126, 0.272, 0.119), vec3<f32>(0.51, 0.37, 0.214), grade);
                let stain = field_pigment(site, footprint, grass);
                let phase = terrain.sun_plane.z * 0.5;
                let grain = sample_detail(painted_bedrock, painted_bedrock_sampler,
                    site * 0.5, world_dx.xz * phase, world_dy.xz * phase).rgb;
                let pigment = clamp(grain / vec3<f32>(0.25, 0.21, 0.16),
                    vec3<f32>(0.4), vec3<f32>(1.6));
                let tone = dot(pigment, vec3<f32>(0.2126, 0.7152, 0.0722));
                var finish = soil * stain * ground_grain(tone, !grass);
                if drift > 0.0 {
                    let ice = vec3<f32>(0.70, 0.818, 0.935) * mix(vec3<f32>(1.0), stain, 0.23);
                    let powder = ice * mix(0.821, 1.106, smoothstep(0.45, 1.48, tone));
                    finish = mix(finish, powder, smoothstep(0.0, 0.58, drift));
                }
                finished_rock = mix(finished_rock, finish, contact);
                bedding_slope *= 1.0 - contact;
                if contact > 0.61 {
                    ground_role = select(6.0, 9.0, grass);
                }
            }
        } else {
            let mineral = mineral_field(rock * 1.4);
            let weather = mineral_field(rock * 0.19);
            let layer = abs(sin(rock.y * select(1.1, 0.78, canyon) + weather * 1.2));
            let fissure = smoothstep(0.035, 0.14, layer);
            let wall = 1.0 - smoothstep(0.35, 0.8, abs(surface.world_normal.y));
            var relief = 1.0;
@if(VOXEL_MATERIAL_LIGHTING) {
            // Keep individual chips at arm's length. At field scale read the
            // larger beds and folds instead of repeating the cracked texture.
            let pixel = max(length(rock_dx), length(rock_dy));
            relief = mix(0.78, 0.36, smoothstep(0.10, 0.42, pixel));
    }
            let surface_detail = (0.94 + mineral * 0.12) * mix(1.0, mix(0.88, 1.0, fissure), wall);
            let detail = mix(1.0, surface_detail, relief);
            let x_rock = sample_detail(painted_bedrock, painted_bedrock_sampler, rock.zy / 40.0, rock_dx.zy / 40.0, rock_dy.zy / 40.0).rgb;
            let z_rock = sample_detail(painted_bedrock, painted_bedrock_sampler, rock.xy / 40.0, rock_dx.xy / 40.0, rock_dy.xy / 40.0).rgb;
            // Broad cap plates use the regular cave-rock scale. Sampling this
            // same asset at 40 units packed many tiny painted lumps onto each
            // native tile and concealed the actual large mineral planes.
            let cap_scale = 144.0;
            let y_rock = sample_detail(painted_bedrock, painted_bedrock_sampler, rock.xz / cap_scale, rock_dx.xz / cap_scale, rock_dy.xz / cap_scale).rgb;
            let x_paint = select(x_rock, x_layer, canyon);
            let z_paint = select(z_rock, z_layer, canyon);
            // Carry some sediment pigment over the shoulder so its cap and shaft
            // meet gradually instead of switching between unrelated materials.
            let canyon_cap = mix(y_rock * vec3<f32>(1.38, 1.05, 0.70), y_layer, 0.30);
            let y_paint = select(y_rock, canyon_cap, canyon);
            let paint = x_paint * weights.x + y_paint * weights.y + z_paint * weights.z;
            let reference = select(vec3<f32>(0.20, 0.205, 0.17), vec3<f32>(0.35, 0.245, 0.12), canyon);
            // Canyon forms should read before their grain. Broad ochre variation
            // remains visible, with quieter caps and restrained sediment bands.
            let paint_strength = select(select(0.82, 0.94, shoreline), mix(0.50, 0.60, wall), canyon);
            // Pale weathered cap beds sit above the warmer sediment faces, as
            // in the source drawing. Blend over the actual shoulder normal so
            // the lighter top describes its shape without a painted border.
            let canyon_bed = mix(vec3<f32>(0.49, 0.37, 0.20), reference, wall);
            let broad_pigment = select(reference, canyon_bed * (0.96 + weather * 0.08), canyon);
            let pigment = mix(broad_pigment, paint, paint_strength * relief);
            finished_rock = pigment * surface.material.base_color.rgb / reference * detail;
        }
        surface.material.base_color = vec4<f32>(finished_rock,
            surface.material.base_color.a);
    }
    // Cave stone and dust use distinct positive map-coordinate tags.
    // Floors use broader, softer paint; source art and live water stay in the atlas.
    if in.uv.x > 90000.0 {
        let category = round(in.uv.y / 100000.0);
        let textured_cave = category == 18.0 || category == 20.0 || category == 22.0;
        let native_cave = category == 10.0 || category == 12.0 || category == 14.0 || category == 26.0 || category == 28.0 || category == 30.0 || category == 32.0 || category == 34.0 || textured_cave;
        let sliding_ice = category == 8.0;
        let lake_ice = category == 11.0;
        let shelf_shoulder = category == 9.0;
        let frozen = category == 3.0 || category == 5.0 || category == 7.0 || sliding_ice || lake_ice || shelf_shoulder;
        let floor_paint = category == 4.0 || category == 5.0 || category == 12.0 || category == 20.0 || category == 30.0 || sliding_ice || lake_ice;
        let tag = category * 100000.0;
        let rock = vec3<f32>(in.uv.x - 100000.0, surface.world_position.y, in.uv.y - tag);
        let rock_dx = vec3<f32>(uv_dx.x, world_dx.y, uv_dx.y);
        let rock_dy = vec3<f32>(uv_dy.x, world_dy.y, uv_dy.y);
        let w = pow(abs(surface.world_normal), vec3<f32>(4.0));
        let weights = w / max(dot(w, vec3<f32>(1.0)), 0.0001);
        // Larger mineral plates support regular cave rock. Frozen surfaces
        // retain their established plate scale and pale crest detail.
        let size = select(select(select(144.0, 96.0, frozen), 160.0, floor_paint), 112.0, sliding_ice || lake_ice);
        let a = sample_detail(painted_bedrock, painted_bedrock_sampler, rock.zy / size, rock_dx.zy / size, rock_dy.zy / size).rgb;
        let b = sample_detail(painted_bedrock, painted_bedrock_sampler, rock.xy / size, rock_dx.xy / size, rock_dy.xy / size).rgb;
        let c = sample_detail(painted_bedrock, painted_bedrock_sampler, rock.xz / size, rock_dx.xz / size, rock_dy.xz / size).rgb;
        let paint = a * weights.x + b * weights.z + c * weights.y;
        let ratio = paint / vec3<f32>(0.25, 0.21, 0.16);
        let grey = dot(ratio, vec3<f32>(0.2126, 0.7152, 0.0722));
        let mineral = select(ratio, vec3<f32>(grey), frozen || native_cave);
        // Retain the existing floor and frozen-rock treatment. Regular rock
        // uses quieter, bounded grain so its fractures and map-space pigment
        // carry the form without bright flecks over every geometric facet.
        let rock_pigment = select(clamp(mineral, vec3<f32>(0.55), vec3<f32>(1.65)), mineral, frozen || floor_paint);
        var paint_amount = select(select(0.42, 0.38, frozen), select(0.65, 0.38, frozen) * 0.32, floor_paint);
        if native_cave && !textured_cave { paint_amount = select(0.18, 0.06, floor_paint); }
        var blended_pigment = rock_pigment;
        if shelf_shoulder {
            // Keep the face paint continuous at the foot of the shoulder,
            // then feather broader cap plates across the rounded crest.
            let cap = smoothstep(0.10, 0.95, abs(surface.world_normal.y));
            let cap_sample = sample_detail(painted_bedrock, painted_bedrock_sampler, rock.xz / 160.0, rock_dx.xz / 160.0, rock_dy.xz / 160.0).rgb;
            let cap_grey = dot(cap_sample / vec3<f32>(0.25, 0.21, 0.16), vec3<f32>(0.2126, 0.7152, 0.0722));
            blended_pigment = mix(rock_pigment, vec3<f32>(cap_grey), cap);
            paint_amount = mix(0.38, 0.38 * 0.32, cap);
        }
        surface.material.base_color = vec4<f32>(surface.material.base_color.rgb
            * mix(vec3<f32>(1.0), blended_pigment, paint_amount), surface.material.base_color.a);
        if terrain.cave_reveal.z < -0.5 && !frozen {
            let footprint = max(length(rock_dx), length(rock_dy));
            let bed = cave_strata(rock, surface.world_normal, surface.material.base_color.rgb,
                floor_paint, footprint);
            surface.material.base_color = vec4<f32>(bed.rgb, surface.material.base_color.a);
            mineral_film = bed.a;
        }
        if sliding_ice || lake_ice {
            // Fine fractured plates sit beneath irregular frost clouds. The
            // field is world registered and has no time term: ice stays still
            // while authored water continues through its separate live mask.
            let plate = sample_detail(painted_bedrock, painted_bedrock_sampler,
                rock.xz / 144.0 + vec2<f32>(0.37, 0.61), rock_dx.xz / 144.0, rock_dy.xz / 144.0).rgb;
            let plate_luma = dot(plate / vec3<f32>(0.25, 0.21, 0.16), vec3<f32>(0.2126, 0.7152, 0.0722));
            let cloud = mineral_field(vec3<f32>(rock.x * 0.015, 7.3, rock.z * 0.015));
            let frost = smoothstep(0.54, 0.82, cloud) * 0.24;
            var pigment = surface.material.base_color.rgb
                * mix(1.0, clamp(plate_luma, 0.45, 1.65), 0.16);
            if sliding_ice {
                // Resolve the dark underside of the crack and its narrower
                // lip in one sample. Both stay on the exact sliding plane.
                let footprint = max(length(rock_dx.xz), length(rock_dy.xz));
                let fold = vec2<f32>(rock.z, -rock.x) * 1.24;
                let fault = lake_pressure_field(fold, 1.24 * footprint);
                let cleft = fault.y * (0.24 + 0.27 * cloud);
                let core = fault.x * (0.15 + 0.49 * cloud);
                pigment = mix(pigment, vec3<f32>(0.028, 0.105, 0.198), cleft);
                pigment = mix(pigment, vec3<f32>(0.60, 0.87, 0.98), core);
                if terrain.cave_reveal.z < -0.5 {
                    // Compressed bubbles and dragged sediment trace a
                    // second, deeper flow underneath the scored surface.
                    let drift = dot(rock.xz, vec2<f32>(0.50, -0.866));
                    let lift = mineral_field(vec3<f32>(rock.xz * 0.067, 0.88));
                    let band = sin(drift * 0.255 + cloud * 3.7 + lift);
                    let waist = smoothstep(0.67, 0.99, band);
                    let fleck = smoothstep(0.42, 0.84, lift);
                    pigment *= 0.85 + 0.21 * cloud + 0.11 * band;
                    pigment += vec3<f32>(0.09, 0.23, 0.28) * waist * fleck;
                }
            }
            if lake_ice {
                let pix=max(length(rock_dx.xz),length(rock_dy.xz));
                let fractures=lake_pressure_field(rock.xz,pix);
                let rim_frost=smoothstep(0.30,0.60,surface.material.base_color.r);
                // The compressed dark wall sits beside a pale narrow core;
                // most of the entire lake remains quiet translucent blue.
                pigment = mix(pigment,vec3<f32>(0.08,0.20,0.30),fractures.y*0.42*(1.0-rim_frost*0.84));
                pigment = mix(pigment,vec3<f32>(0.59,0.79,0.84),fractures.x*0.78*(1.0-rim_frost*0.74));
                // Sparse trapped air inclusions are underneath the plate, not
                // oversized white circles embossed on the surface.
                let bubble_grid=rock.xz/8.7;
                let bubble_cell=floor(bubble_grid);
                let bubble_id=mineral_hash(vec3<f32>(bubble_cell,26.7));
                let bubble_center=vec2<f32>(mineral_hash(vec3<f32>(bubble_cell,61.2)),
                    mineral_hash(vec3<f32>(bubble_cell,73.5)))*0.55+0.23;
                let bubble_d=length((fract(bubble_grid)-bubble_center)*8.7);
                let bubble=(1.0-smoothstep(0.20,0.38+pix*0.35,bubble_d))
                    *step(0.91,bubble_id)*(1.0-smoothstep(0.7,1.5,pix));
                pigment=mix(pigment,vec3<f32>(0.41,0.66,0.75),bubble*0.30*(1.0-rim_frost));

            }
            surface.material.base_color = vec4<f32>(mix(pigment,
                vec3<f32>(0.60, 0.82, 0.81), frost * select(1.0,0.48,lake_ice)), surface.material.base_color.a);
        }
    }
@if(!VOXEL_DRY) {
    if terrain.water_enabled.x > 0.5 && !room_paint && !room_prop
        && !park_water && !fountain_bowl && !fountain_pool && !fountain_stone && !fountain_stream {
        let water = textureSampleLevel(water_mask, water_mask_sampler, in.uv, 0.0);
        let kind = water.rg;
        if max(kind.x, kind.y) > 0.5 {
            // Interpolate only the last received source step, never predict a
            // future frame. The blend finishes even if source animation stops.
            let elapsed = (mesh_view_bindings::globals.time - terrain.water_phase.x + 3600.0) % 3600.0;
            let blend = clamp(elapsed / max(terrain.water_phase.y, 0.001), 0.0, 1.0);
            let step = select(terrain.water_phase.z, terrain.water_phase.w, kind.y > 0.75);
            let phase = water.b * 6.2831853 - step * (1.0 - blend);
            let map = (surface.world_position.xz + terrain.water_enabled.zw) / max(terrain.water_enabled.y, 0.001);
            let open_water = terrain.water_enabled.x == 2.0;
            let tohjo_water = terrain.water_enabled.x == 4.0;
            let native_cave_water = terrain.water_enabled.x == 3.0 || tohjo_water;
            let source_water = surface.material.base_color.rgb;
            let source_outdoor_water = open_water && abs(terrain.water_deep.w) > 1.5;
            let palette_current = (native_cave_water && terrain.water_deep.w > 0.5)
                || (source_outdoor_water && terrain.water_deep.w > 1.5);
            source_painted = source_painted || source_outdoor_water || (tohjo_water && palette_current);
            let indoor_pool = !native_cave_water && terrain.water_style.w > 0.0 && terrain.water_style.w < 0.2;
            let deep_hint = select(select(vec3<f32>(0.018, 0.095, 0.125),
                vec3<f32>(0.023, 0.12, 0.18), open_water), vec3<f32>(0.018, 0.075, 0.24), indoor_pool);
            let crest_hint = select(select(vec3<f32>(0.24, 0.46, 0.46),
                vec3<f32>(0.48, 0.72, 0.65), open_water), vec3<f32>(0.40, 0.62, 0.90), indoor_pool);
            let shallow_hint = select(select(vec3<f32>(0.065, 0.23, 0.25),
                vec3<f32>(0.12, 0.39, 0.37), open_water), vec3<f32>(0.055, 0.26, 0.56), indoor_pool);
            let woodland_pool = open_water && terrain.water_style.w == 0.20;
            // Source lighting still modulates the water, with a restrained mineral
            // blue-green depth instead of a saturated magnification of atlas blue.
            let source_deep = mix(terrain.water_deep.rgb,
                terrain.water_deep.rgb * 0.20 + shallow_hint * 0.22,
                select(0.0, 0.78, source_outdoor_water));
            let deep = select(select(deep_hint, vec3<f32>(0.018, 0.075, 0.105), woodland_pool),
                source_deep, palette_current);
            let crest = select(select(crest_hint, vec3<f32>(0.24, 0.38, 0.42), woodland_pool),
                terrain.water_foam.rgb, palette_current);
            let pool_tone = select(select(shallow_hint, vec3<f32>(0.065, 0.20, 0.22), woodland_pool),
                mix(deep,crest,select(0.28,0.035,source_outdoor_water)),palette_current);
            let pool_phase = mix(terrain.water_motion.y, terrain.water_motion.x, blend);
            let stream = stream_at(map);
            let distances = shore_distances(map);
            let distance = distances.x;
            let depth_distance = distances.y;
            let water_pixel = max(length(world_dx.xz), length(world_dy.xz))
                / max(terrain.water_enabled.y, 0.001);
            var optics: WaterOptics;
            if open_water && terrain.water_deep.w > 2.5 && terrain.water_style.w > 0.25 {
                wind_water = true;
                // Regional source palettes supply pigment and night exposure;
                // their white pixels become reflection/foam, never tiled paint.
                let depth_color = terrain.water_deep.rgb * 0.72;
                let shallow_color = mix(depth_color, terrain.water_foam.rgb, 0.22);
                var bearing = 1.0;
                if stream.half_width == 0.0 {
                    bearing = local_bearing(map, in.uv, kind.x);
                }
                optics = rippled_pool_optics(map, stream, bearing, distance, depth_distance, pool_phase, water_pixel, blend,
                    depth_color, shallow_color, crest, terrain.water_style, surface.V);
            } else if terrain.cave_reveal.z < -0.5 && palette_current {
                // Only the authenticated pool consumes the live wave phase.
                // The shallows pick up the local lamp colour around islands
                // and piers as well as along the outer wall.
                optics = rippled_pool_optics(map, stream, kind.x, distance, depth_distance, pool_phase, water_pixel, blend,
                    deep, mix(deep, crest, 0.34), crest, terrain.water_style, surface.V);
                let caustic = optics.caustic * exp(-depth_distance * 0.52);
                let meniscus = 1.0 - smoothstep(0.04, 0.16, distance);
                optics.color += crest * (0.52 * caustic + 0.13 * meniscus);
            } else if tohjo_water && palette_current {
                optics = rippled_pool_optics(map, stream, kind.x, distance, depth_distance, pool_phase, water_pixel, blend,
                    deep * 0.88, mix(deep, crest, 0.10), crest, terrain.water_style, surface.V);
            } else if indoor_pool {
                // The authenticated Cerulean pool uses short, low ripples and
                // shallow caustics. Keep its blue pool pigment and quiet indoor
                // reflections; it receives neither coastal wash nor cloud sheen.
                optics = rippled_pool_optics(map, stream, kind.x, distance, depth_distance, pool_phase, water_pixel, blend,
                    deep_hint, shallow_hint, crest_hint, terrain.water_style, surface.V);
            } else {
                optics = pool_optics(map, distance, depth_distance, deep, pool_tone, crest,
                    terrain.water_style, surface.V);
            }
            var pool = optics.color;
            if terrain.water_contact.w > 0.5 && kind.x > 0.5 && terrain.water_motion.z <= 0.0
                && terrain.water_deep.w < 2.5 {
                // A swimmer disturbs only authenticated water, in map space.
                // Fine uneven rings make contact legible without moving the
                // floor, tinting the actor, or creating a separate decal mesh.
                let relative = map - terrain.water_contact.xy;
                let angle = atan2(relative.y, relative.x);
                let radius = length(relative) + sin(angle * 3.0 + pool_phase) * 0.13
                    + sin(angle * 7.0 - pool_phase * 2.0) * 0.05;
                let body = terrain.water_contact.z;
                let envelope = smoothstep(body * 0.65, body, radius)
                    * (1.0 - smoothstep(body * 1.05, body * 2.0, radius));
                let ring = pow(max(sin(radius * 8.5 - pool_phase * 2.0), 0.0), 18.0);
                let arc = 0.28 + 0.72 * smoothstep(0.16, 0.55,
                    0.5 + 0.5 * sin(angle * 3.0 + radius * 4.0 + pool_phase * 2.0));
                pool = mix(pool, crest, ring * envelope * arc * 0.18);
            }
            let rippled = pool;
            let vortex = kind.y > 0.25 && kind.y < 0.75;
            water_normal = optics.normal;
            water_caustic = crest*optics.caustic;
            // Depth follows land, so a piling cannot clear a patch of sky
            // over deep water. Shelves keep enough transmitted bed light.
            let sky_depth = select(1.0, 0.50 + 0.50*smoothstep(0.15,3.3,depth_distance),
                wind_water && terrain.water_deep.w > 3.5);
            water_reflection = vec4<f32>(optics.fresnel, optics.glint,
                terrain.water_style.w*sky_depth, select(1.0, 0.0, kind.y > 0.75));
            var pool_impact = 0.0;
            if terrain.water_foam.w > 4.5 {
                if terrain.water_foam.w > 5.5 {
                    // The pothole in the 2D Kettle drawing is at (160, 188)
                    // with radii of 28 and 24 source pixels. Its drowned
                    // lip catches the current in broken arcs under the foam.
                    let r = (map - vec2<f32>(20.0, 23.5)) / vec2<f32>(3.5, 3.0);
                    if dot(r,r) < 1.8 {
                        let flow = vec2<f32>(sin(pool_phase), cos(pool_phase));
                        let scour = town_grain(r * 3.83 + 0.26 * flow);
                        let contact = optics.contact.x + optics.contact.y;
                        let rim = length(r) + (scour - 0.5) * 0.15
                            + sin(r.y * 6.2 - r.x) * 0.032 - 0.09 * contact;
                        let hollow = 1.0 - smoothstep(0.52, 1.08, rim);
                        let wash = town_grain(r * 7.4 + flow * 0.58);
                        let arc = sin(rim * 24.0 + pool_phase * 2.0 + wash * 3.7);
                        let lip = (1.0 - smoothstep(0.04, 0.26, abs(rim - 0.91)))
                            * smoothstep(0.49, 0.92, arc) * (0.14 + 0.86 * wash);
                        let still = deep * vec3<f32>(0.61, 0.54, 0.49)
                            + vec3<f32>(0.006, 0.019, 0.021);
                        pool = mix(pool, still, 0.78 * hollow * (1.0 - min(1.0, abs(contact))));
                        pool = mix(pool, crest, lip * 0.38);
                        water_caustic *= 1.0 - 0.82 * hollow;
                        water_reflection.z *= 1.0 - 0.48 * hollow;
                    }
                }
                // The local atlas sample may supply a neighboring clock.
                // Locate the actual falls by the water's retained position.
                let uv = (map - terrain.water_bounds.xy) / max(terrain.water_bounds.zw, vec2<f32>(1.0));
                var aeration = water_impact(uv);
                if stream.half_width > 0.0 {
                    // Suppress the straight line of foam immediately
                    // above each lip. Retain the incoming splash where
                    // the upper chute strikes an intermediate shelf.
                    let rollover = smoothstep(-1.12, 1.65, stream.past_lip);
                    let arriving = 1.0 - smoothstep(0.9, 2.15, stream.from_head);
                    aeration *= max(rollover, arriving);
                }
                if aeration > 0.001 {
                    let height = surface.world_position.y / max(terrain.water_enabled.y, 0.001);
                    let site = map + terrain.water_chart.xy;
                    let edge = 0.20 * sin(site.x * 3.72 + pool_phase * 2.0)
                        + 0.13 * sin(site.x * 8.84 - pool_phase * 3.0);
                    // The toe tracks each chute's length, including both
                    // shelves and both branches of the Kettle. Remaining
                    // aeration lies in the receiving pool or spray fringe.
                    var churn = 1.0;
                    if stream.past_lip >= 0.0 && stream.drop_length > 0.0 {
                        churn = smoothstep(0.62, 0.92, (stream.past_lip + edge) / stream.drop_length);
                    }
                    let bubbles = river_froth(site, height, pool_phase, water_pixel, aeration,
                        churn, stream, optics.contact);
                    let channel = mix(deep * vec3<f32>(0.71, 1.34, 1.08),
                        crest * vec3<f32>(0.27, 0.61, 0.77), 0.18 + bubbles.z * 0.36);
                    let white = mix(crest, vec3<f32>(max(max(crest.r, crest.g), crest.b)), 0.48);
                    let light = mix(channel, white, bubbles.y) * (1.0 + min(0.0, optics.contact.x) * 0.30);
                    pool = mix(pool, light, bubbles.x);
                    // An opaque sheet of bubbles scatters light instead of
                    // mirroring the horizontal sky over the whole waterfall.
                    foam_scatter = smoothstep(0.04, 0.78, bubbles.x);
                    water_reflection.z *= 1.0 - 0.82 * bubbles.x;
                    water_caustic *= 1.0 - bubbles.x;
                }
            } else if terrain.water_deep.w <= 3.5 {
                // Other Minnesota lakes have constant opaque mask alpha.
                // Preserve the original impact sample on cave and legacy art.
                pool_impact = water_impact(in.uv);
            }
            var receiving_pool = pool;
            var falling = rippled;
            // Lake fragments skip the cascade's turbulence and nine-cell foam
            // neighborhood. The richer pool optics do not add a waterfall pass
            // over every body of water.
            if kind.y > 0.75 || pool_impact > 0.001 {
            // Continuous ribbons follow the authenticated cascade phase,
            // rather than magnifying the atlas's eight-pixel foam checker.
            // Detail is continuous in map space, including the landing;
            // magnified atlas pixels must not become square splash patches.
            // Layer broken filaments over broad sheets. Periodic phase offsets
            // close at the authored animation loop; there is no independent clock.
            let turbulence = mineral_field(vec3<f32>(map.x * 0.72,
                map.y * 0.38 + sin(phase) * 0.30, 13.7 + cos(phase) * 0.30));
            let threads = mineral_field(vec3<f32>(map.x * 3.8,
                map.y * 1.15 + sin(phase) * 0.42, 37.2 + cos(phase) * 0.42));
            let drift = sin(map.y * 1.7 - phase + turbulence * 3.0) * 0.68;
            let ribbon = sin(map.x * 8.7 + drift + turbulence * 4.2);
            let streak = pow(max(ribbon, 0.0), 12.0);
            let breaks = smoothstep(0.27, 0.72, threads);
            let sheet = smoothstep(0.26, 0.76, turbulence);
            let filament = pow(max(sin(map.x * 21.3 + turbulence * 3.0
                + sin(map.y * 2.1 - phase) * 0.4), 0.0), 10.0) * breaks;
            let froth = clamp(sheet * 0.29 + streak * breaks * 0.36 + filament * 0.25
                + select(0.0, 0.12, tohjo_water), 0.0, 0.88);
            // Entrained air lightens the authenticated hue toward its own
            // brightest channel, never replacing a native cave palette with teal.
            let aerated = mix(crest, vec3<f32>(max(max(crest.r, crest.g), crest.b)), 0.28);
            let falling_sheet = mix(select(vec3<f32>(0.035, 0.15, 0.19), mix(deep,crest,0.10),palette_current),
                select(vec3<f32>(0.62, 0.81, 0.80),aerated,palette_current), froth);
            // The slope meets the lower pool at its real zero-height datum.
            // Feather flow into that pool, with irregular foam at the impact,
            // instead of ending the brighter waterfall in a straight color seam.
            // Cave receiving pools use the lower floor's zero datum. Treating
            // the native two-pixel recess as two whole source cells put the
            // foam ramp below the sheet and prevented a visible landing blend.
            let elevation = max(surface.world_position.y, 0.0) / max(terrain.water_enabled.y, 0.001);
            let impact = 1.0 - smoothstep(0.0, 0.75, elevation);
            // Rotate and bend the foam domain so the noise lattice cannot
            // appear as enlarged square pixels at the landing. Two moderate
            // scales form soft, overlapping clusters rather than bright grit.
            let foam_map = vec2<f32>(map.x * 0.82 - map.y * 0.57,
                map.x * 0.57 + map.y * 0.82);
            // Impact foam belongs to the receiving water's clock on both
            // sides of the join; a separate cascade phase would split it.
            let foam_phase = select(phase, pool_phase, tohjo_water);
            let foam_bend = vec2<f32>(sin(map.y * 1.3 + sin(foam_phase)),
                cos(map.x * 1.1 + cos(foam_phase))) * 0.19;
            let mist = foam_clusters((foam_map + foam_bend) * vec2<f32>(1.9, 1.6)
                + vec2<f32>(sin(foam_phase), cos(foam_phase)) * 0.24);
            let droplets = mineral_field(vec3<f32>((foam_map - foam_bend) * vec2<f32>(7.3, 6.1)
                + vec2<f32>(7.1 + sin(foam_phase) * 0.38, cos(foam_phase) * 0.38), 71.9));
            let spray = smoothstep(0.18, 0.94, mist * 0.62 + droplets * 0.38);
            let foam_strength = select(spray * 0.26, 0.12 + spray * 0.42, tohjo_water);
            let landing = mix(rippled, select(vec3<f32>(0.43, 0.65, 0.64),aerated,palette_current), foam_strength);
            falling = mix(falling_sheet, landing, impact);
            // The same fine foam continues onto authenticated pool slots below
            // this cascade, with a smooth footprint in its own mask channel.
            receiving_pool = mix(rippled, select(vec3<f32>(0.43, 0.65, 0.64),aerated,palette_current),
                foam_strength * pool_impact);
            }
            if tohjo_water {
                // Aeration builds as the sheet turns over its rounded lip.
                // Both level ends retain the neighboring basin's exact optics.
                let slope = 1.0 - abs(surface.world_normal.y);
                falling = mix(receiving_pool, falling, smoothstep(0.015, 0.18, slope));
            }
            // Only complete Dragon's Den source drawings use the middle
            // role value. Their current shares the adjacent live pool phase.
            var pool_surface = receiving_pool;
            if vortex {
                let pool_warp = mineral_field(vec3<f32>(map.x * 0.38 + sin(phase) * 0.12,
                    map.y * 0.43 + cos(phase) * 0.12, 91.3));
                let radial = fract(map / 4.0) * 4.0 - vec2<f32>(1.0);
                let radius = length(radial);
                let angle = atan2(radial.y, radial.x);
                let spiral = sin(angle * 3.0 + radius * 14.0 - phase * 2.0 + pool_warp * 1.1);
                let whirl_crest = smoothstep(0.70, 0.98, spiral)
                    * smoothstep(0.12, 0.40, radius);
                let hollow = 1.0 - smoothstep(0.08, 0.52, radius);
                let swirling = mix(pool, deep * 0.48, hollow * 0.70);
                let eddy = mix(swirling, crest, whirl_crest * 0.38);
                let whirl_blend = 1.0 - smoothstep(0.72, 1.0, radius);
                pool_surface = mix(receiving_pool, eddy, whirl_blend);
            }
            var flowing_water = mix(pool_surface, falling, select(kind.y, 0.0, vortex));
            if (native_cave_water || source_outdoor_water) && !palette_current {
                // Missing authenticated palette art cannot select foreign
                // teal. Keep the actual source surface until it is available.
                flowing_water = source_water;
                water_reflection = vec4<f32>(0.0);
            }
            surface.material.base_color = vec4<f32>(flowing_water, surface.material.base_color.a);
        }
    }
}
}
    let view_position = mesh_view_bindings::view.view_from_world * surface.world_position;
    // The grid is shared by dry land and water, including scaled encounter
    // geometry. Actor paintings, overlays and surveys keep their own lighting.
    let cell = terrain.water_enabled.y;
    let registered = cell > 0.0 && terrain.guide_survey.x < 0.5;
    let scenery = registered && water_reflection.w < 0.5;
    let outdoors = terrain.sun_plane.z > 0.0 || terrain.cave_reveal.z > 0.5
        || terrain.water_enabled.x == 2.0;
    let cavern = terrain.cave_reveal.x > 0.5;
    var visibility = 1.0;
    var directional_energy = 0.0;
    var sun_tint = vec3<f32>(1.0);
    var sun_direction = vec3<f32>(0.0, 1.0, 0.0);
    var sunlight_facing = 1.0;
    var water_sun = 0.0;
    var ceramic_sun = 0.0;
    for (var light_id = 0u; light_id < mesh_view_bindings::lights.n_directional_lights; light_id += 1u) {
        let light = mesh_view_bindings::lights.directional_lights[light_id];
        let energy = dot(light.color.rgb, vec3<f32>(0.2126, 0.7152, 0.0722));
        if energy > directional_energy {
            sun_tint = light.color.rgb / max(energy, 0.0001);
            sun_direction = light.direction_to_light;
            sunlight_facing = max(dot(surface.world_normal, light.direction_to_light), 0.0);
        }
        directional_energy = max(directional_energy, energy);
        if water_reflection.w > 0.5 {
            let half_sum = surface.V + light.direction_to_light;
            let half_vector = half_sum / max(length(half_sum), 0.0001);
            water_sun = max(water_sun, pow(max(dot(water_normal, half_vector), 0.0), select(96.0,52.0,formal_park)));
        }
@if(!VOXEL_MATERIAL_LIGHTING) {
        if town_ceramic {
            let half_sum = surface.V + light.direction_to_light;
            let half_vector = half_sum / max(length(half_sum), 0.0001);
            // Broad, low-energy dielectric lobe on the authored tile normals.
            // It reveals closed courses without recoloring their source paint.
            ceramic_sun=max(ceramic_sun,
                pow(max(dot(surface.world_normal,half_vector),0.0),24.0)
                * max(dot(surface.world_normal,light.direction_to_light),0.0));
        }
}
        if (light.flags & DIRECTIONAL_LIGHT_FLAGS_SHADOWS_ENABLED_BIT) != 0u {
            var shadow = fetch_directional_shadow(light_id, surface.world_position,
                surface.world_normal, view_position.z, surface.frag_coord.xy);
@if(VOXEL_MATERIAL_LIGHTING && VOXEL_HDR && !NO_ARRAY_TEXTURES_SUPPORT && !WEBGL2) {
            if registered {
                let spread = select(0.15, 0.062 + 0.055 * water_cloud_cover(), outdoors);
                shadow = penumbra(light_id, surface.world_position, surface.world_normal,
                    view_position.z, shadow, spread, cell);
            }
}
            visibility = min(visibility, shadow);
        }
    }
    // y/z are zero for every ordinary world material. Encounter-owned clones
    // carry the source black/white cue without altering the shared world atlas.
    // Retain authored face shading, but respond to the actual ambient and
    // directional light energies. The normal 80/3000 scene retains its palette;
    // dimmed cavern lights reduce every surface, including actors, uniformly.
    let ambient_gain = clamp(dot(mesh_view_bindings::lights.ambient_color.rgb,
        vec3<f32>(0.2126, 0.7152, 0.0722)) / 80.0, 0.0, 1.0);
    let ambient_luminance = dot(mesh_view_bindings::lights.ambient_color.rgb,
        vec3<f32>(0.2126, 0.7152, 0.0722));
    let ambient_tint = mesh_view_bindings::lights.ambient_color.rgb / max(ambient_luminance, 0.0001);
    let sun_gain = clamp(directional_energy / 3000.0, 0.0, 1.0);
    // Only the registered, ground-facing native Guide receives the survey
    // fill. Retain real cast-shadow geometry and contact but avoid the
    // doubled theatrical dark/warm key across an entire map.
    let survey_day = select(0.0,smoothstep(0.60,0.95,sun_gain),
        terrain.guide_survey.x > 0.5 && terrain.sun_plane.z > 0.0);
    visibility = mix(visibility,1.0,0.27*survey_day);
    let day = smoothstep(0.43, 0.91, sun_gain);
    var exterior_day = 0.0;
@if(VOXEL_MATERIAL_LIGHTING && VOXEL_HDR)
    exterior_day = select(0.0, day, terrain.sun_plane.z > 0.0 && water_reflection.w < 0.5);
    var indirect_occlusion = vec3<f32>(1.0);
@if(SCREEN_SPACE_AMBIENT_OCCLUSION) {
    // These palette-preserving materials bypass StandardMaterial's Lambert
    // response, so sample the native contact pass explicitly for sky fill.
    let ao_pixel = vec2<i32>(in.position.xy - mesh_view_bindings::view.viewport.xy);
    let contact = textureLoad(mesh_view_bindings::screen_space_ambient_occlusion_texture, ao_pixel, 0i).r;
    // Sheltered corners get much less sky than the middle of a room.
    // This only attenuates fill, independently of direct light and emission.
    var contact_strength = select(0.45, 0.67, terrain.sun_plane.z > 0.0);
@if(VOXEL_MATERIAL_LIGHTING && VOXEL_HDR)
    contact_strength = select(contact_strength, mix(0.67, 0.86, exterior_day), scenery);
    indirect_occlusion = vec3<f32>(mix(1.0, clamp(contact, 0.3, 1.0), contact_strength));
}
    var diffuse_occlusion = indirect_occlusion;
@if(SCREEN_SPACE_AMBIENT_OCCLUSION && VOXEL_MATERIAL_LIGHTING && VOXEL_HDR) {
    // Multiple diffuse bounces in a corner return some of the blocked fill
    // in the material's own hue. Leave specular sky reflections occluded.
    let pigment = clamp(surface.material.base_color.rgb, vec3<f32>(0.0), vec3<f32>(1.0));
    let bounce = select(0.48 * exterior_day, select(0.48, 0.27, cavern), scenery && !outdoors);
    diffuse_occlusion /= vec3<f32>(1.0) - (vec3<f32>(1.0) - indirect_occlusion) * pigment * bounce;
}
    var crown = false;
    var broadleaf = false;
    var foliage = contact_grass;
@if(VERTEX_UVS_A) {
    crown = abs(in.uv.x - 86300.0) < 0.5;
    // Seasonal leaves carry an explicit material band. Dark red maples
    // still transmit light when their autumn pigment resembles bark.
    broadleaf = crown && in.uv.x > 86300.03125;
    foliage = foliage || crown || abs(in.uv.x - 86600.0) < 0.5
        || (abs(in.uv.x - 86100.0) < 0.5 && in.uv.y < 128.0 && abs(in.uv.y) > 0.001);
}
    var corner = vec4<f32>(surface.world_normal, 1.0);
@if(VOXEL_MATERIAL_LIGHTING && VOXEL_HDR && DEPTH_PREPASS && NORMAL_PREPASS && !MULTISAMPLED) {
    if scenery && !foliage && !town_glass && group_opacity >= 0.999 {
        let pixel = max(min(length(world_dx), length(world_dy)), 0.0001);
        corner = corner_light(in.position, surface.world_position.xyz, surface.world_normal,
            pixel, cell, sun_direction, sun_gain * visibility, outdoors);
    }
}
    var shaded = surface.material.base_color.rgb * (diffuse_occlusion * ambient_tint * (0.55 * ambient_gain)
        + sun_tint * (0.45 * sun_gain * visibility));
@if(VOXEL_MATERIAL_LIGHTING) {
    if scenery && !outdoors && !source_painted && !atlas_paint {
        let sky = ambient_tint * ambient_gain;
        let key = sun_tint * sun_gain;
        if cavern {
            let up = clamp(surface.world_normal.y * 0.5 + 0.5, 0.0, 1.0);
            let facing = dot(surface.world_normal, sun_direction);
            let wrapped = mix(clamp((facing + 0.48) / 1.48, 0.0, 1.0),
                cel_key(facing + 0.11, normal_footprint), 0.62);
            let ambient = sky * diffuse_occlusion * mix(0.71, 1.0, up);
            shaded = surface.material.base_color.rgb * (ambient * 0.60
                + key * visibility * (0.22 + 0.78 * wrapped) * 0.48);
        } else {
            // Window and lamp bakes are already part of the pigment.
            shaded = surface.material.base_color.rgb * room_diffuse(corner.xyz,
                sun_direction, sky, key, diffuse_occlusion, visibility, normal_footprint);
        }
    }
}
    if atlas_paint {
        // Studio pigment is fixed across the day. Separate skylight from
        // direct light so a shaded porch keeps its color under a warm sunset
        // and the moon leaves the window glass brighter than the siding.
        // The glass itself has a separate emitter tag. The live map palette
        // below already carries the clock and stays outside this treatment.
        let sky_view = clamp(0.5 + 0.5 * surface.world_normal.y, 0.0, 1.0);
        let fill = mix(vec3<f32>(1.0), ambient_tint, 0.62)
            * (ambient_gain * mix(0.29, 0.61, sky_view)) * diffuse_occlusion;
        let shade = mix(1.0, visibility, smoothstep(0.55, 0.95, sun_gain));
        let key = mix(vec3<f32>(1.0), sun_tint, 0.72)
            * (0.57 * sun_gain * shade * sunlight_facing);
        shaded = surface.material.base_color.rgb * (fill + key);
    } else if terrain.cave_reveal.z > 0.5 {
        // Exterior grove daylight preserves painted colors in cast shade.
        // Visibility still comes from the real shadow geometry, so
        // scrolling and orbit cannot move a painted patch of sunlight.
        // Broad sky fill keeps painted detail readable in shade. A modest
        // hemisphere response gives rounded leaves and raised roof courses
        // volume without applying full Lambert shading over authored paint.
        // Neutral fill preserves the surface pigment. Its temperature
        // follows the scene light instead of repainting warm paths cyan.
        let town_fill = select(1.0, 0.75+0.11*survey_day, terrain.cave_reveal.z > 1.5);
        let sky = mix(vec3<f32>(0.62), vec3<f32>(0.72),
            clamp(surface.world_normal.y * 0.5 + 0.5, 0.0, 1.0)) * town_fill;
        // Keep cast shade on the same color axis as the lit surface. Mixing
        // the cooler ambient tint into dawn's yellow light turned its path
        // shadows gray-green. Geometry changes brightness, not the pigment.
        let fill_tint = sun_tint;
        // Weak dawn/dusk light should not stamp a hard building silhouette
        // over the path. Keep the ambient surface color prominent until the
        // direct light approaches full daytime strength.
        let shadow_contrast = smoothstep(0.55, 0.95, sun_gain);
        let sunlight_visibility = mix(1.0, visibility, shadow_contrast);
        let daylight = painted_light(sky * fill_tint * ambient_gain,
            sun_tint * (0.96 * sun_gain * (0.72 + 0.28 * sunlight_facing)),
            sunlight_visibility, diffuse_occlusion, sunlight_facing, exterior_day);
        // Painted geometry retains its authored pigment, while boughs, leaf
        // folds and rock courses now face the actual sun. This mild response
        // separates their volume without full PBR or another lighting pass.
        let hemisphere = 0.88 + 0.12 * max(surface.world_normal.y, 0.0);
        shaded = surface.material.base_color.rgb * daylight * hemisphere;
    }
    if styled_outdoor_rock {
        // Outdoor mineral is sculpted volume. Let its facets face the real
        // sun instead of retaining the flat fill used for source paintings.
        let hemisphere = mix(vec3<f32>(0.33, 0.355, 0.36),
            vec3<f32>(0.48, 0.49, 0.45),
            clamp(surface.world_normal.y * 0.5 + 0.5, 0.0, 1.0));
        let sky = hemisphere * ambient_tint * ambient_gain * diffuse_occlusion;
        let direct = sun_tint * sunlight_facing * sun_gain * visibility * 0.82;
        shaded = surface.material.base_color.rgb * (sky + direct);
    }
    if source_painted {
        // Source paint is independent of the older map-specific daylight
        // selection above. The atlas already supplied morning/day/night
        // paint; a second moon tint turns white source fences electric blue.
        // Retain real face, contact and cast-shadow modulation in every map
        // whose exact authored material roles select live source paint.
        // The town flag changes cast shade only, never source pigment or the
        // forest fill. Low-energy dawn/night still suppress cast contrast.
        let town_fill = select(1.0, 0.75+0.11*survey_day, terrain.cave_reveal.z > 1.5);
        let source_sky = mix(vec3<f32>(0.62), vec3<f32>(0.72),
            clamp(surface.world_normal.y * 0.5 + 0.5, 0.0, 1.0)) * town_fill;
        let source_shadow_contrast = smoothstep(0.55, 0.95, sun_gain);
        let source_visibility = mix(1.0, visibility, source_shadow_contrast);
        let town_facing = mix(1.0, 0.65 + 0.35 * sunlight_facing,
            select(0.0, source_shadow_contrast, town_source_paint || town_timber));
        // A white float needs sculpted face shading instead of a luminous
        // pale cap. Its native palette already supplies the night color.
        let buoy_facing = select(1.0, 0.45 + 0.55 * sunlight_facing, source_buoy);
        let source_light = painted_light(source_sky, vec3<f32>(0.96 * town_facing * buoy_facing),
            source_visibility, diffuse_occlusion, sunlight_facing, exterior_day);
        let source_hemisphere = 0.94 + 0.06 * max(surface.world_normal.y, 0.0);
        shaded = surface.material.base_color.rgb * source_light * source_hemisphere;
@if(!VOXEL_MATERIAL_LIGHTING) {
        if town_ceramic {
            let facing=clamp(abs(dot(surface.world_normal,surface.V)),0.0,1.0);
            let fresnel=0.04+0.96*pow(1.0-facing,5.0);
            let reflected=reflect(-surface.V,surface.world_normal);
            let sky=smoothstep(-0.15,0.65,reflected.y);
            // Neutral sky/sun reflection is separate from the live pigment.
            // Suppress it with weak light so night's source black stays black.
            let sheen=(0.12*fresnel*sky*indirect_occlusion
                +vec3<f32>(0.045*ceramic_sun*visibility))*source_shadow_contrast;
            shaded+=sheen;
        }
}
        if town_timber {shaded*=mix(1.0,timber_pigment,source_shadow_contrast);}
        if town_glass {
            // Closed authored panes retain opaque source paint. A shallow
            // edge recess and bounded sky sheen supply glass depth without
            // repainting the live day/night hue or adding a reflection pass.
            let edge=min(min(pane.x,1.0-pane.x),min(pane.y,1.0-pane.y));
            let recess=mix(0.88,1.0,smoothstep(0.0,0.09,edge));
            let facing=abs(dot(surface.world_normal,surface.V));
            let fresnel=pow(1.0-clamp(facing,0.0,1.0),5.0);
            let reflected=reflect(-surface.V,surface.world_normal);
            let sky=clamp(reflected.y*0.5+0.5,0.0,1.0);
            let sheen=(0.04+0.16*fresnel)*sky;
            // Source clerestories need a visible recess and sky gradient at
            // normal game distance, while keeping their live palette hue.
            let pane_light=select(recess+0.10*(pane.y-0.5)+sheen,
                recess*(0.56+0.34*pane.y)+sheen*1.4,source_glass);
            shaded*=mix(1.0,pane_light,source_shadow_contrast);
            if source_glass {
                // A broad reflected sky patch distinguishes closed glass
                // from painted infill. It stays subordinate to the native
                // pigment and disappears with daylight, leaving lamp policy
                // and the authored night palette authoritative.
                let diagonal=pane.y+pane.x*0.35;
                let sky_patch=smoothstep(0.22,0.42,diagonal)
                    *(1.0-smoothstep(0.65,0.88,diagonal));
                // The raised game camera often reflects the lower hemisphere
                // in vertical panes. Keep a subdued ground reflection there
                // rather than losing the entire glass finish below the sky.
                let reflection=mix(vec3<f32>(0.16,0.20,0.21),
                    vec3<f32>(0.48,0.66,0.78),sky)*source_light;
                shaded=mix(shaded,reflection,
                    (0.14+0.32*sky_patch)*source_shadow_contrast);
            }
        }
    }
    var clay = 0.0;
@if(VOXEL_MATERIAL_LIGHTING) {
    let matte_scenery = scenery && !town_glass && !city_source_window && !luminous_glass
        && !frozen_platform && spoon_finish < 1.0;
    if matte_scenery && !outdoors && (atlas_paint || source_painted) {
        shaded *= cel_fill(dot(corner.xyz, sun_direction), normal_footprint);
    }
    if outdoors && matte_scenery {
        // Real panes, wet reflections, fires and signage retain their own
        // finish. The live palette already carries evening and moonlight.
        var n = corner.xyz;
        var paint = surface.material.base_color.rgb;
        var width = normal_footprint;
        if styled_outdoor_rock {
            n = bounded_bump(n, bedding_slope);
            // Keep tiny changes in the grade of one continuous high plane
            // inside a single cel band. Steep breaks keep a firmer edge.
            width += 0.045 + smoothstep(0.4, 0.98, n.y) * 0.17 + 0.07 * length(bedding_slope);
        }
        if source_stone_relief && atlas_paint {
            // The exposed strata already have strongly painted light and
            // dark beds. Compress those values before adding live relief.
            let value = dot(paint, vec3<f32>(0.24, 0.66, 0.10));
            paint *= 0.69 + 0.31 * sqrt(0.28 / max(0.06, value));
            paint += vec3<f32>(0.057, 0.046, 0.033) * (1.0 - smoothstep(0.03, 0.39, value));
        }
@if(VERTEX_UVS_A) {
        if crown {
            // Rooted sprays carry cantilever flex proportional to squared
            // height. The treetop sees more sky than its sheltered skirt.
            // Group small leaf facets into one diffuse mass per bough.
            let weights = crown_material_weights(paint, n);
            let leaf = select(weights.x, 1.0, broadleaf);
            let tip = smoothstep(0.05, 0.44, sqrt(max(in.uv.y, 0.0) / cell));
            let lift = vec3<f32>(0.0, 0.33 + 0.45 * tip, 0.0);
            n = normalize(n + lift * leaf);
            // Treat a spray as a soft volume. Turn the whole lit shoulder
            // toward the sky and leave a cool recess under its neighbor.
            // The chart includes elevation so stacked branches differ.
            let tree = surface.world_position.xyz / max(cell, 0.001)
                + vec3<f32>(terrain.sun_plane.x, 0.0, terrain.sun_plane.y);
            let spray = relief_field(tree * vec3<f32>(1.27, 1.87, 1.27));
            let ridge = smoothstep(0.26, 0.80, 0.69 * spray.w + 0.31 * tip);
            let up = 0.32 + 0.68 * smoothstep(-0.28, 0.85, n.y);
            n = bounded_bump(n, spray.xyz * (0.135 * leaf));
            let washed = mix(vec3<f32>(0.80, 0.84, 1.01), vec3<f32>(1.24, 1.16, 0.84),
                0.60 * tip + 0.40 * ridge);
            paint *= mix(vec3<f32>(1.0), washed, leaf);
            // Filtered light inside the needles is stronger than bark
            // bounce. Protect flowers, frost and warm seasonal pigments.
            let green = smoothstep(0.007, 0.058, paint.g - paint.r) * leaf;
            let bud = up * (0.27 + 0.73 * ridge) * (0.39 + 0.61 * tip);
            paint += (vec3<f32>(0.006, 0.013, 0.010)
                + vec3<f32>(0.048, 0.061, 0.010) * bud) * green;
            // Light filters through the tops of the sprays even when an
            // individual facet faces away. Retain cooler shaded recesses.
            let value = dot(paint, vec3<f32>(0.22, 0.68, 0.10));
            paint = mix(paint, vec3<f32>(value), 0.115 * leaf);
            // Sun picks out the upper boughs in a large mass before the
            // light falls on individual leaves. Avoid a bright pinstripe
            // on every upward-facing triangle in the lower canopy.
            let cluster = 0.29 + 0.71 * tip;
            n = normalize(mix(n, vec3<f32>(0.0, 1.0, 0.0), leaf * cluster * 0.22));
            width += leaf * (0.076 + 0.075 * (1.0 - tip));
        } else if contact_grass {
            let tip = smoothstep(0.0, 1.23, max(in.uv.y, 0.0) / cell);
            // Let thin green blades pass light into the lower half of
            // the clump. A narrow golden rim survives on seed heads.
            let leaf = smoothstep(0.016, 0.098, paint.g - paint.r);
            let rib = 0.48 + 0.33 * tip;
            n = normalize(n + vec3<f32>(0.0, rib, 0.0));
            paint *= mix(vec3<f32>(0.66, 0.70, 0.81), vec3<f32>(1.06, 1.03, 0.97), tip);
            let jade = vec3<f32>(0.66 + 0.23 * tip, 1.12, 1.26 - 0.16 * tip);
            paint = mix(paint, paint * jade + vec3<f32>(0.003, 0.018, 0.009), leaf);
            width += 0.14 + 0.06 * leaf;
        }
}
        let sky = mix(vec3<f32>(1.0), ambient_tint, 0.35) * ambient_gain;
        let key = mix(vec3<f32>(1.0), sun_tint, 0.49) * sun_gain;
        let cover = water_cloud_cover();
        let shadow_light = cel_visibility(visibility);
        let color = clay_diffuse(paint, n, surface.V, sun_direction,
            sky, key, diffuse_occlusion, shadow_light, width);
        clay = day * (select(0.92, 0.95, foliage) - 0.18 * cover);
        shaded *= mix(cel_fill(dot(n, sun_direction), width), vec3<f32>(1.0), day);
        shaded = mix(shaded, color, clay);
    }
}
    shaded *= woodland_floor_light;
    // Spoonbridge's authenticated material roles survive the basin fitting
    // pass. The berry is clear-coated lacquer, not flat saturated plastic.
    // Steel reflects broad sky and dark surroundings; the bronze stem has
    // quieter optics. Camera and light changes move the reflection naturally.
    if spoon_finish>=1.0 && spoon_finish<=3.0 {
        let normal=normalize(surface.world_normal);
        let facing=max(dot(normal,sun_direction),0.0);
        let view_cos=clamp(abs(dot(normal,surface.V)),0.0,1.0);
        let reflected=reflect(-surface.V,normal);
        let sky=smoothstep(-0.18,0.72,reflected.y);
        let fresnel=0.04+0.96*pow(1.0-view_cos,5.0);
        let hv=normalize(surface.V+sun_direction+vec3<f32>(0.0001));
        let nh=max(dot(normal,hv),0.0);
        let base=surface.material.base_color.rgb;
        let lacquer=spoon_finish==1.0;
        let steel=spoon_finish==3.0;
        let frosted=select(0.0,smoothstep(0.77,0.93,base.b),steel);
        let diffuse=base*(indirect_occlusion*ambient_tint*(0.26+0.30*max(normal.y,0.0))*ambient_gain
            +sun_tint*sun_gain*visibility*(0.10+0.62*facing));
        let environment=mix(vec3<f32>(0.10,0.16,0.20),vec3<f32>(0.74,0.86,0.98),sky);
        let reflectance=select(select(0.13,0.20,lacquer),0.54,steel)*(1.0-0.72*frosted);
        let environment_light=environment*(0.38*ambient_gain+0.62*sun_gain)*reflectance*(0.38+0.62*fresnel);
        let highlight=pow(nh,select(select(24.0,76.0,lacquer),42.0,steel))*facing
            *sun_gain*visibility*(1.0-0.86*frosted);
        shaded=diffuse*select(1.0,0.72,steel)+environment_light
            +sun_tint*highlight*select(select(0.16,0.48,lacquer),0.64,steel);
    }
    var reflected_sky = 1.0;
    if water_reflection.w > 0.5 {
@if(VOXEL_MATERIAL_LIGHTING && VOXEL_HDR && DEPTH_PREPASS && NORMAL_PREPASS && !MULTISAMPLED) {
        // Reflected banks belong to clear water. A slope cutoff alone
        // switches that darkening across a single triangle on a steep
        // chute. Fade it into the foam before the crest turns downward.
        if registered && surface.world_normal.y > 0.65 && foam_scatter < 1.0 {
            let cover = reflected_cover(surface.world_position, surface.V, water_normal,
                cell, max(length(world_dx), length(world_dy))) * (1.0 - foam_scatter);
            reflected_sky = 1.0 - 0.91 * cover;
            // The reflected silhouette darkens the blue sheet without
            // replacing the source shallows, wash or underwater caustics.
            shaded *= 1.0 - cover * (0.23 + 0.36 * water_reflection.x);
        }
}
        // Camera-dependent sky sheen and the actual directional light reflect
        // off the level water surface. Real scene shadows still suppress direct sun;
        // the normal scene energies also dim these effects at night/in caves.
        var sky = mix(vec3<f32>(0.15, 0.30, 0.36), vec3<f32>(0.46, 0.64, 0.68),
            clamp(water_normal.y * 0.5 + 0.5, 0.0, 1.0));
        var sky_response = water_reflection.x * 0.65 + water_reflection.y * 0.045;
        if wind_water || formal_park {
            let reflected = reflect(-surface.V, water_normal);
            let sky_height = smoothstep(0.0, 0.85, reflected.y);
            // Broad, low-contrast cloud reflections bend with the wave normal.
            // A sharp high-frequency cloud field stamps a dark checker onto
            // the short wave groups. Keep cloud volume at a wider sky scale.
            // Scene light supplies exposure/tint; Bevy's environment
            // map below supplies the current sky's specular radiance as well.
            let weather=water_cloud_cover();
            let cloud_field = mineral_field(reflected * vec3<f32>(1.7, 2.2, 1.7))*0.72
                +mineral_field(reflected*vec3<f32>(3.4,3.0,3.4)+vec3<f32>(7.4,15.1,2.6))*0.28;
            let cloud = smoothstep(0.37, 0.76, cloud_field+weather*0.25);
            sky = mix(vec3<f32>(0.42, 0.64, 0.78), vec3<f32>(0.16, 0.38, 0.68), sky_height);
            sky = mix(sky, vec3<f32>(0.80, 0.88, 0.94), cloud * 0.22);
            sky_response = 0.08 + water_reflection.x * 1.1 + water_reflection.y * 0.20;
            if terrain.water_deep.w > 3.5 {
                // Keep horizon fill broad. Grazing facets already collect
                // the sky probe through Fresnel and can otherwise clip white.
                let horizon = 1.0 - smoothstep(0.0, 0.72, reflected.y);
                sky = mix(vec3<f32>(0.115, 0.36, 0.69), vec3<f32>(0.70, 0.85, 0.93),
                    horizon * 0.76 + cloud * 0.22);
                sky_response = 0.13 + water_reflection.x * 0.86 + horizon * 0.23
                    + water_reflection.y * 0.15;
                if terrain.water_deep.w > 4.5 {
                    let green = mix(vec3<f32>(0.091, 0.188, 0.189), vec3<f32>(0.32, 0.42, 0.46), cloud);
                    sky = mix(sky, green, 0.81 * horizon);
                    sky_response = 0.073 + water_reflection.x * 0.93 + horizon * 0.145
                        + water_reflection.y * 0.11;
                }
            }
            if formal_park {
                // A sheltered garden sees sky overhead and the muted green
                // horizon, not exposed-lake whitecaps. Reflection depends
                // on the viewer and live sky, not a painted landscape texture.
                let horizon=1.0-smoothstep(0.10,0.63,reflected.y);
                let reflected_wood=vec3<f32>(0.145,0.24,0.19);
                sky=mix(sky,reflected_wood,horizon*0.34);
                sky_response=0.125+water_reflection.x*0.93+water_reflection.y*0.14;
            }
            // Storm cloud decks give a broad gray reflection; moonlit water
            // reflects a low-energy actual sky instead of the daytime blue.
            let night_sky=1.0-smoothstep(0.40,0.75,sun_gain);
            let overcast_sky=mix(vec3<f32>(0.39,0.46,0.51),vec3<f32>(0.62,0.68,0.71),1.0-sky_height);
            sky=mix(sky,overcast_sky,weather*0.82);
            sky=mix(sky,mix(vec3<f32>(0.040,0.073,0.135),vec3<f32>(0.085,0.14,0.20),cloud),night_sky*0.78);
            if water_aurora_active() && sun_gain < 0.68 {
                // Reflect the sky arc, softened by the wind. The rippled normal
                // already accounts for wave motion and the viewer's position.
                let phase = mesh_view_bindings::globals.time * 0.251327412
                    * select(0.0,1.0,terrain.water_motion.w>0.0);
                let along = dot(reflected.xz, vec2<f32>(0.86, 0.51));
                let side = dot(reflected.xz, vec2<f32>(-0.51, 0.86));
                let arc = 0.105 + 0.056 * sin(5.0 * along + phase)
                    + 0.024 * sin(13.0 * along - phase + 2.0 * side);
                let height = reflected.y - arc;
                let glow = smoothstep(-0.075, 0.04, height)
                    * (1.0 - smoothstep(0.04, 0.34, height));
                let night = 1.0 - smoothstep(0.40, 0.68, sun_gain);
                let tint = mix(vec3<f32>(0.012, 0.295, 0.174), vec3<f32>(0.12, 0.04, 0.22),
                    smoothstep(0.015, 0.19, height));
                shaded += tint * glow * night * (1.0 - cloud * 0.65) * water_reflection.z * reflected_sky;
            }
        }
        let sky_weight = clamp(sky_response
            * water_reflection.z, 0.0, 0.35) * reflected_sky;
        shaded = mix(shaded, sky * ambient_tint * ambient_gain, sky_weight);
        shaded = shaded + sun_tint * water_sun * sun_gain * visibility * reflected_sky
            * select(select(0.035 + water_reflection.x * 0.16,
                0.65 + water_reflection.x * 1.5, wind_water),
                0.17+water_reflection.x*0.48+water_reflection.y*0.075,formal_park) * water_reflection.z;
        // Only direct light makes caustics. The same ripple normals determine
        // Fresnel reflection, leaving less transmitted energy at grazing views.
        shaded = max(shaded + water_caustic*sun_tint*sun_gain*visibility
            * max(sun_direction.y,0.0)*(1.0-water_reflection.x),vec3<f32>(0.0));
    }
    var film = 0.0;
    var film_normal = surface.world_normal;
@if(VOXEL_MATERIAL_LIGHTING) {
    // Authored roles control the BRDF without recoloring source paint or
    // applying a second diffuse sun response over baked face shading.
    // x = perceptual roughness, y = normal-incidence reflectance, z = strength.
    var response = vec3<f32>(surface.material.perceptual_roughness,
        dot(surface.material.reflectance, vec3<f32>(0.333333)) * 0.08, 0.0);
    if source_paving { response = vec3<f32>(0.94, 0.025, 0.30); }
    if source_fabric { response = vec3<f32>(0.98, 0.02, 0.15); }
    if ns_floor_kind >= 0.0 {
        let k=ns_floor_kind;
        let cloth=(k==3.0 || k==4.0 || k==7.0 || k==8.0 || k==19.0 || k==20.0 || k==21.0);
        response=select(select(vec3<f32>(0.42,0.035,0.55),vec3<f32>(0.64,0.035,0.55),k<=2.0),vec3<f32>(0.94,0.02,0.18),cloth);
        if k>=15.0 && k<=17.0 { response=vec3<f32>(0.63,0.045,0.43); }
        if k==18.0 { response=vec3<f32>(0.64,0.035,0.55); }
        if k==22.0 { response=vec3<f32>(0.76,0.023,0.30); }
        if k==23.0 { response=vec3<f32>(0.63,0.035,0.42); }
        if k==24.0 { response=vec3<f32>(0.48,0.035,0.60); }
        if k==25.0 { response=vec3<f32>(0.68,0.035,0.38); }
        if k==26.0 { response=vec3<f32>(0.57,0.045,0.53); }
        if k==27.0 || k==28.0 { response=vec3<f32>(0.57,0.031,0.48); }
        if k==29.0 { response=vec3<f32>(0.71,0.027,0.39); }
        if k>=30.0 { response=vec3<f32>(0.64,0.032,0.48); }
        if k>=35.0 && k<40.0 { response=vec3<f32>(0.45,0.045,0.58); }
        if k==45.0 { response=vec3<f32>(0.55,0.048,0.55); }
    }

    if training_floor { response=vec3<f32>(0.69,0.035,0.40); }
    if source_concrete { response = vec3<f32>(0.97, 0.02, 0.30); }
    if source_mineral { response = vec3<f32>(0.96, 0.025, 0.30); }
@if(VOXEL_HDR) {
    if source_mineral || source_stone_relief || styled_outdoor_rock {
        response = vec3<f32>(0.92, 0.028, 0.36);
    }
}
    if source_buoy { response = vec3<f32>(0.65, 0.035, 0.40); }
    if town_paint_kind == 0.0 { response = vec3<f32>(0.40, 0.04, 0.85); } // ceramic
    if town_paint_kind == 1.0 { response = vec3<f32>(0.94, 0.025, 0.35); } // plaster
    if town_paint_kind == 2.0 { response = vec3<f32>(0.82, 0.035, 0.50); } // clay
    if town_paint_kind == 3.0 { response = vec3<f32>(0.97, 0.025, 0.30); } // mortar
    if town_paint_kind == 4.0 { response = vec3<f32>(0.92, 0.025, 0.35); } // mineral slate
    if town_timber { response = vec3<f32>(0.72, 0.035, 0.55); }
    if enclosing_wall { response = vec3<f32>(0.90, 0.035, 0.35); }
    if frozen_platform { response = vec3<f32>(0.28, 0.025, 0.70); }
@if(VERTEX_UVS_A) {
    if in.uv.x > 90000.0 && round(in.uv.y / 100000.0) == 11.0 {
        let glazed=1.0-smoothstep(0.28,0.54,surface.material.base_color.r);
        response=vec3<f32>(mix(0.70,0.23,glazed),0.035,mix(0.24,0.72,glazed));
    }
}
    if town_glass || city_source_window { response = vec3<f32>(0.16, 0.04, 0.90); }
    var N = surface.N;
    if styled_outdoor_rock {
        N = bounded_bump(N, bedding_slope);
    }
    if water_reflection.w > 0.5 {
        response = vec3<f32>(0.22, 0.02, water_reflection.z);
        N = water_normal;
    }
@if(VOXEL_HDR) {
    // Ground cover is registered to the continuous regional plane, including
    // across route joins. The fine layer vanishes before it can shimmer in
    // the distance. Neither layer changes the walking or shadow geometry.
    if ground_role >= 6.0 && ground_role <= 11.0 && terrain.sun_plane.z > 0.0
        && water_reflection.w < 0.5 && surface.world_normal.y > 0.60 {
        let site = surface.world_position.xz * terrain.sun_plane.z + terrain.sun_plane.xy;
        let footprint = max(length(world_dx),length(world_dy)) * terrain.sun_plane.z;
        let soil = ground_role == 6.0 || ground_role == 11.0;
        let turf = ground_role == 7.0 || ground_role == 9.0;
        let pitch = select(select(6.4,4.6,soil),3.7,turf);
        let amp = select(select(0.044,0.117,soil),0.088,turf);
        let clod = water_noise_gradient(site * pitch,67.3);
        let coarse = relief_fade(footprint * pitch);
        var slope = clod.yz * (amp * coarse);
        var tone = (clod.x - 0.5) * coarse * select(0.07,0.19,soil || turf);
        let close = relief_fade(footprint * 16.0);
        if close > 0.0 {
            // A second oblique grain breaks up parallel rows of packed dirt.
            // Rotate its gradient back into world coordinates before lighting.
            let grain_axes = mat2x2<f32>(vec2<f32>(0.8,0.6),vec2<f32>(-0.6,0.8));
            let fine = water_noise_gradient(grain_axes * site * 16.0,18.2);
            let chips = smoothstep(0.52,0.91,fine.x);
            slope += (transpose(grain_axes) * fine.yz) * (amp * 0.71 * close);
            tone += (chips - 0.24) * close * select(0.052,0.17,soil);
        }
        let geom = surface.world_normal;
        let grit = bounded_bump(geom,vec3<f32>(slope.x,0.0,slope.y));
        N = normalize(N + grit - geom);
        let rake = max(dot(grit,sun_direction),0.0) - max(dot(geom,sun_direction),0.0);
        shaded *= 1.0 + (tone + clamp(0.83 * rake,-0.17,0.17) * sun_gain * visibility)
            * (1.0 - 0.64 * clay);
        response = vec3<f32>(select(0.80,0.94,turf) + tone * 0.28,0.028,select(0.36,0.13,turf));
    }
    // High is the only modeled-world profile that enables HDR. The
    // low/software and browser Balanced pipelines retain their original
    // material cost. Apply only authenticated hard/wood materials in a real Minnesota
    // outdoor scene; no atlas sprites, foliage, skin, water, emitters or
    // interior palettes can accidentally inherit this relief. All shadow
    // and occluder passes continue using the true geometric normal.
    let craft_mineral=source_stone_relief||styled_outdoor_rock||source_mineral;
    let craft_solid=source_paving||source_concrete||town_paint_kind>=0.0||craft_mineral;
    if terrain.sun_plane.z>0.0 && water_reflection.w<0.5
        && !frozen_platform && !town_glass && !city_source_window && (craft_solid||town_timber) {
        let unit=max(terrain.water_enabled.y,0.001);
        let world=vec3<f32>(surface.world_position.x+terrain.water_enabled.z,
            surface.world_position.y,surface.world_position.z+terrain.water_enabled.w)/unit;
        let footprint=max(length(world_dx),length(world_dy))/unit;
        let geom=surface.world_normal;
        var gradient=vec3<f32>(0.0);
        var value=0.5;
        var roughness_variation=0.04;
        var relief_weight=0.80;
        // Distinct matte profiles, with larger shallow mineral relief and
        // trowelled plaster rather than common generic noise/specularity.
        if craft_solid {
            var frequency=vec3<f32>(5.0);
            var height=0.023;
            var pore_frequency=vec3<f32>(23.0);
            var pore_height=0.0038;
            if source_paving {frequency=vec3<f32>(8.0,5.0,8.0);height=0.015;pore_height=0.0027;}
            if source_road {frequency=vec3<f32>(12.0,5.0,12.0);height=0.009;pore_height=0.0020;}
            if source_concrete {frequency=vec3<f32>(6.0);height=0.012;pore_height=0.0020;}
            if town_paint_kind==0.0 {frequency=vec3<f32>(4.0,6.0,4.0);height=0.009;pore_height=0.0010;roughness_variation=0.065;}
            if town_paint_kind==1.0 {frequency=vec3<f32>(7.0,4.0,7.0);height=0.008;pore_height=0.0018;}
            if town_paint_kind==2.0 {frequency=vec3<f32>(8.0,3.5,8.0);height=0.013;pore_height=0.0024;}
            if town_paint_kind==3.0 {frequency=vec3<f32>(11.0);height=0.012;pore_height=0.0028;}
            if town_paint_kind==4.0 {frequency=vec3<f32>(4.0,11.0,4.0);height=0.018;pore_height=0.0024;}
            if craft_mineral {frequency=vec3<f32>(4.6,5.8,4.6);height=0.029;pore_frequency=vec3<f32>(19.0);pore_height=0.0040;}
            let coarse=relief_fade(footprint*max(max(frequency.x,frequency.y),frequency.z));
            let pore=relief_fade(footprint*max(max(pore_frequency.x,pore_frequency.y),pore_frequency.z));
            if coarse>0.0 {
                let field=relief_field(world*frequency);
                gradient=field.xyz*frequency*height*coarse;
                value=mix(0.5,field.w,coarse);
            }
            if pore>0.0 {
                let field=relief_field(world*pore_frequency+vec3<f32>(11.3,4.7,29.1));
                gradient+=field.xyz*pore_frequency*pore_height*pore;
                value=mix(value,field.w,0.28*pore);
            }
        }
@if(VERTEX_UVS_A) {
        if town_timber {
            // Long narrow fibers follow the model's actual UV member axis.
            // A lower-frequency annual-ring warp prevents uniform scratches.
            let freq=vec2<f32>(14.0,0.68);
            let warped=timber_relief_uv+vec2<f32>(
                0.025*sin(timber_relief_uv.y*1.7),0.0);
            let fade=relief_fade(max(length(uv_dx*freq),length(uv_dy*freq)));
            if fade>0.0 {
                let wood=timber_relief(warped*freq);
                let slope=wood.xy*freq*fade;
                let warp_x=0.0425*cos(timber_relief_uv.y*1.7);
                let corrected=vec2<f32>(slope.x,slope.y+slope.x*warp_x);
                gradient=relief_uv_gradient(geom,world_dx,world_dy,
                    dot(corrected,uv_dx)*unit*0.010,dot(corrected,uv_dy)*unit*0.010);
                value=mix(0.5,wood.z,fade);
            }
            roughness_variation=0.13;
            relief_weight=0.68;
        }
}
        let bumped=bounded_bump(geom,gradient);
        N=normalize(N+(bumped-geom));
        response.x=clamp(response.x+(value-0.5)*roughness_variation,0.12,1.0);
        // Relative diffuse key change adds actual raking-light depth rather
        // than painting extra dark speckles over the existing source colors.
        let key_delta=max(dot(bumped,sun_direction),0.0)-max(dot(geom,sun_direction),0.0);
        shaded*=1.0+clamp(key_delta*relief_weight,-0.19,0.19)*sun_gain*visibility*(1.0-0.53*clay);
    }
}
    // A film coats only surveyed horizontal ground surfaces in actual rain.
    // At first the porous material darkens. The depressions then connect
    // and reflect the sky before the higher dry aggregate gets covered.
    let pavement = source_paving || source_concrete || ground_role == 8.0;
    let porous = ground_role == 6.0 || ground_role == 7.0 || ground_role == 9.0
        || ground_role == 10.0 || ground_role == 11.0;
    if water_raining() && terrain.sun_plane.z > 0.0 && (pavement || porous)
        && !frozen_platform && water_reflection.w < 0.5 && surface.world_normal.y > 0.81 {
        let world = surface.world_position.xz * terrain.sun_plane.z + terrain.sun_plane.xy;
        let pixel = max(length(world_dx),length(world_dy)) * terrain.sun_plane.z;
        let saturation = smoothstep(0.02,0.90,water_cloud_cover());
        let grade = smoothstep(0.81,0.996,surface.world_normal.y);
        let basin = water_noise_gradient(world*0.42,49.3);
        let fine = water_noise_gradient(world*1.8,79.6);
        let hollows = 0.72*basin.x + 0.28*fine.x;
        let soaked = saturation * grade * (0.86 + 0.14*hollows);
        shaded *= mix(1.0,select(0.78,0.68,pavement),soaked);
        if pavement || ground_role == 6.0 {
            let aa = 0.076 + min(0.20,pixel*0.36);
            let threshold = mix(0.90,select(0.68,0.49,pavement),saturation);
            film = soaked * smoothstep(threshold-aa,threshold+aa,hollows);
            let phase = mesh_view_bindings::globals.time * terrain.sun_plane.w * 7.85398163;
            let ripple = rain_ripple(world * 1.31,phase,pixel);
            let slope = fine.yz * 0.017 + ripple.xy * 0.18;
            film_normal = normalize(vec3<f32>(slope.x,1.0,slope.y));
            N = normalize(mix(N,film_normal,0.89*film));
            let damp = mix(response.x,0.57,soaked);
            response.x = mix(damp,0.17,film);
            response.y = mix(response.y,0.022,film);
            response.z = max(response.z,0.38*soaked + 0.55*film);
            let ring = film*ripple.z*(0.014+0.056*sun_gain*visibility);
            shaded += vec3<f32>(0.76,0.87,1.0)*ring;
        }
    }
    var metallic = clamp(surface.material.metallic, 0.0, 1.0);
@if(VOXEL_HDR && VERTEX_UVS_A) {
    // Northstar GLB finishes use the atlas paint tag plus two 6-bit
    // factors in negative V. Ordinary paint and animated fair pieces
    // retain their own responses. See scenery_finish::material_uv.
    if abs(in.uv.x - 86400.0) < 0.5 && in.uv.y < -0.5 && in.uv.y > -4096.5 {
        let finish_code = round(-in.uv.y) - 1.0;
        let roughness_code = floor(finish_code / 64.0);
        metallic = (finish_code - 64.0 * roughness_code) / 63.0;
        response = vec3<f32>(roughness_code / 63.0, 0.04, 0.68);
        // Leave room for tinted sky and sun reflections in the painted key.
        shaded *= 1.0 - 0.32 * metallic;
    }
}
    if metallic > 0.0 { response.z = max(response.z, metallic); }
    if response.z > 0.0 {
        let perceptual_roughness = clamp(response.x, 0.12, 1.0);
        let ndotv = clamp(dot(N, surface.V), 0.001, 1.0);
        let F0 = mix(vec3<f32>(response.y), surface.material.base_color.rgb, metallic);
        let fresnel = F0 + (vec3<f32>(1.0) - F0) * pow(1.0 - ndotv, 5.0);
        let half_sum = surface.V + sun_direction;
        let H = half_sum / max(length(half_sum), 0.0001);
        // Normalised bounded specular lobe; broad matte materials cannot turn
        // into shiny plastic, and small highlights have a finite energy budget.
        let exponent = min(2.0 / pow(perceptual_roughness, 4.0) - 2.0, 512.0);
        let lobe = pow(max(dot(N, H), 0.0), exponent) * (exponent + 2.0) / 8.0;
        let direct_specular = min(lobe, 8.0) * max(dot(N, sun_direction), 0.0)
            * sun_gain * visibility;
        shaded += F0 * sun_tint * direct_specular * response.z * 0.22;
@if(ENVIRONMENT_MAP) {
        var layer: LayerLightingInput;
        layer.N = N;
        layer.R = reflect(-surface.V, N);
        layer.NdotV = ndotv;
        layer.perceptual_roughness = perceptual_roughness;
        layer.roughness = perceptual_roughness * perceptual_roughness;
        var ranges: ClusterableObjectIndexRanges;
        let environment = compute_radiances(layer, &ranges, surface.world_position.xyz, false);
        // PBR actors consume the sky's physical cd/mÂ² before exposure. This
        // palette shader already owns its 80/3000 light-energy response above;
        // retain normalized sky color here instead of applying that physical
        // scale a second time to painted diffuse fill and reflections.
        let sky_color_scale = 1.0 / max(mesh_view_bindings::light_probes.intensity_for_view, 1.0);
        // Source palettes already carry time-of-day temperature. Keep their
        // diffuse sky fill neutral while reflections carry the actual sky hue.
        var irradiance = environment.irradiance * sky_color_scale;
        if source_painted { irradiance = vec3<f32>(dot(irradiance, vec3<f32>(0.2126,0.7152,0.0722))); }
        shaded += surface.material.base_color.rgb * irradiance * diffuse_occlusion
            * (1.0 - metallic) * 0.09 * response.z;
        shaded += environment.radiance * sky_color_scale * fresnel * response.z * indirect_occlusion * reflected_sky;
}
    }
}
    if terrain.sun_plane.z > 0.0 {
        // Let sky fill cool a cast shadow, while the low sun picks out
        // bevels and the sunward tips of foliage. Preserve source pigments
        // under the moon and leave luminous windows to the emission pass.
        let gap = sun_breaks(surface.world_position.xyz, sun_direction);
        let face = smoothstep(0.0, 0.9, sunlight_facing);
        let open_sky = clamp(surface.world_normal.y * 0.5 + 0.5, 0.0, 1.0);
        var fill = mix(vec3<f32>(0.62, 0.65, 0.75), vec3<f32>(0.84, 0.91, 1.08), open_sky);
@if(VOXEL_MATERIAL_LIGHTING && VOXEL_HDR) {
        // Sheltered eaves see warm reflected ground light, while horizontal
        // planes see cool skylight. The same projected cloud field softens
        // this return across a whole building, including its shaded sides.
        let ground = mix(vec3<f32>(0.65, 0.69, 0.78), vec3<f32>(0.93, 0.76, 0.57), gap);
        let hemisphere = mix(ground, vec3<f32>(0.80, 0.92, 1.12), open_sky);
        fill = mix(fill, hemisphere, exterior_day);
}
        let warm_beam = mix(vec3<f32>(0.69, 0.81, 0.99), vec3<f32>(1.20, 1.09, 0.93), gap);
        let beam = mix(warm_beam,mix(vec3<f32>(0.90,0.94,1.0),vec3<f32>(1.035,1.025,1.0),gap),survey_day*0.82);
        var light = mix(fill, beam, visibility * (0.27 + 0.73 * face));
@if(VOXEL_HDR && VERTEX_UVS_A) {
        // The rooted crown tag is exclusive to native tree geometry; the
        // grass tag owns actual blade strips. No prop, sprite or water role
        // can pick up the foliage response from its color alone.
        if foliage {
            let native_blade = contact_grass;
            let understory = !crown && !contact_grass;
            let pigment=surface.material.base_color.rgb;
            let weights = select(crown_material_weights(pigment, surface.world_normal),
                vec2<f32>(1.0, 0.0), broadleaf);
            let snow=select(weights.y,0.0,native_blade);
            let grass_leaf=select(weights.x,mix(0.30,0.88,weights.x),native_blade);
            let leaf=select(grass_leaf,mix(0.56,0.94,weights.x)*(1.0-snow),understory);
            let woody=clamp(1.0-leaf-snow,0.0,1.0);
            let normal=surface.world_normal;
            let ndotl=dot(normal,sun_direction);
            // Thin, layered leaf/needle surfaces have a broad wrapped
            // diffuse response rather than the hard lit/unlit break of wax.
            let wrapped=clamp((ndotl+0.36)/1.36,0.0,1.0);
            let key_weight=mix(face,wrapped,leaf*0.84);
            // Wood remains a denser matte volume. Cold cap pigment belongs
            // to the actual modeled snow surface; keep its sun neutral and
            // its underside softly cool, not saturated green/blue plastic.
            let matte_fill=mix(vec3<f32>(0.68,0.72,0.75),
                vec3<f32>(0.88,0.92,0.97),open_sky);
            let woody_fill=mix(fill,matte_fill,0.32*woody);
            let leaf_fill=mix(woody_fill,matte_fill,leaf*0.74);
            let snow_fill=mix(vec3<f32>(0.70,0.76,0.83),vec3<f32>(0.92,0.95,1.0),open_sky);
            let diffuse_fill=mix(leaf_fill,snow_fill,snow);
            let diffuse_beam=mix(beam,vec3<f32>(1.06,1.035,0.985),leaf*0.72+snow*0.84);
            light=mix(diffuse_fill,diffuse_beam,visibility*(0.24+0.76*key_weight));
            // A connected patch of sky and ground reflection follows a stand
            // through its canopy. Preserve the hue of flowers and snow.
            let site=surface.world_position.xz*terrain.sun_plane.z+terrain.sun_plane.xy;
            let growth=town_grain(site*vec2<f32>(0.116,0.175)+vec2<f32>(4.91,-1.74));
            let fresh=smoothstep(0.14,0.92,growth+0.14*open_sky);
            let washed=mix(vec3<f32>(0.76,0.95,1.22),vec3<f32>(1.08,1.02,0.91),fresh);
            let sprig=smoothstep(0.009,0.082,pigment.g-pigment.r)
                *smoothstep(0.012,0.075,pigment.g-pigment.b);
            let leaf_color=mix(vec3<f32>(1.0),washed,sprig*leaf);
            let scattering=vec3<f32>(0.004,0.012,0.023)*sprig*leaf
                *(1.0-visibility*key_weight)*day*ambient_gain;
            shaded=shaded*mix(vec3<f32>(1.0),leaf_color,day)+scattering;
            // Bounded single-scattering approximation on translucent
            // needle/leaf rims only. The lobe appears when the light really
            // lies behind a leaf relative to the camera, not as an emissive
            // halo in the crown's shaded interior or moonlit snow.
            let back=max(dot(-sun_direction,surface.V),0.0);
            let rim=smoothstep(0.02,0.70,-ndotl)*back*back;
            let transmission=leaf*rim*day*sun_gain*(0.18+0.82*visibility)
                *select(0.095,0.070,native_blade);
            shaded+=pigment*mix(vec3<f32>(1.0),sun_tint,0.55)*transmission;
        }
}
        // The cel ramp already includes the diffuse sun and hemisphere.
        // Retain moving cloud cover without multiplying the key in twice.
        light = mix(light, mix(vec3<f32>(1.0), cloud_light(gap), visibility), clay);
        shaded *= mix(vec3<f32>(1.0), light, day);
        // High daylight has already resolved sky visibility per material.
        // Preserve the broad contact pass on the other profiles and water.
        shaded *= mix(vec3<f32>(1.0), indirect_occlusion, 0.6 * (day - exterior_day));
        // Keep the warm key in the sunlit faces without clipping the
        // brightest autumn reds and golds to the same flat pigment.
        let excess = max(shaded - vec3<f32>(0.65), vec3<f32>(0.0));
        shaded -= (day - exterior_day) * excess * excess / (vec3<f32>(0.42) + excess);
@if(VOXEL_MATERIAL_LIGHTING && VOXEL_HDR) {
        // Roll the peak off along the original RGB ray. Compressing red
        // first shifts a bright orange roof toward yellow as the sun moves.
        let peak = max(shaded.r, max(shaded.g, shaded.b));
        let shoulder = max(peak - 0.65, 0.0);
        let reduction = shoulder * shoulder / (max(peak, 0.001) * (0.56 + shoulder));
        shaded *= 1.0 - exterior_day * reduction;
}
    }
    // Convex joins already turn the cel key. A recessed join still loses
    // diffuse skylight even when there is no direct light in the reveal.
    shaded *= mix(corner.w, 1.0, select(0.67, 0.22, corner.w < 1.0) * clay);
    if terrain.ground_contacts[0].w != 0.0 && surface.world_normal.y > 0.35 && water_reflection.w < 0.5 {
        shaded *= 1.0 - ground_occlusion(surface.world_position.xyz);
    }
    // Outdoor mouths admit soft sky light along the approach. Descending
    // shafts remain occluded; neither ladders nor pits become light sources.
    var exit_fill = 0.0;
    for (var i = 0u; i < 4u; i += 1u) {
        let exit = terrain.cave_exits[i];
        let radius = abs(exit.w);
        if radius <= 0.0 { continue; }
        let axis = sign(exit.w);
        let delta = surface.world_position.xyz - exit.xyz;
        let approach = smoothstep(-2.0, 4.0, delta.z * axis);
        let reach = max(delta.z * axis - radius * 0.225, 0.0);
        let depth = 1.0 - smoothstep(radius * 0.35, radius, reach);
        let half_width = radius * 0.14 + reach * 0.60;
        let width = 1.0 - smoothstep(half_width * 0.60, half_width, abs(delta.x));
        let height = 1.0 - smoothstep(radius * 0.20, radius * 0.62, abs(delta.y));
        // Sky enters above the lip and slopes down onto lower walking ground.
        // Deep recessed shafts still fall below that illuminated envelope.
        let above_lip = smoothstep(-1.5, 0.0, delta.y + reach * 0.45);
        let facing = 0.35 + 0.65 * max(dot(surface.world_normal,
            normalize(vec3<f32>(-delta.x * 0.08, 0.65, -axis))), 0.0);
        exit_fill = max(exit_fill, approach * depth * width * height * above_lip * facing);
    }
    shaded += surface.material.base_color.rgb * terrain.cave_sky.rgb * (1.30 * terrain.cave_sky.w * exit_fill);
    // The distant outdoor opening receives sky exposure. Its hue remains
    // the authenticated 2D mineral highlight; the shaded tunnel lining and
    // floor spill establish depth without a white lamp or bloom.
@if(VERTEX_UVS_A) {
    if in.uv.x > 90000.0 && round(in.uv.y / 100000.0) == 28.0 {
        shaded += surface.material.base_color.rgb * 0.50;
    }
    if abs(in.uv.x - 86750.0) < 0.5 {
        let t = mesh_view_bindings::globals.time * select(0.0, 9.424777961, terrain.water_motion.w > 0.0);
        let churn = 0.5 + 0.5 * sin(in.uv.y + t + 0.68 * cos(in.uv.y * 0.8 - t * 0.5));
        shaded *= 0.84 + 0.21 * churn;
        shaded += vec3<f32>(0.17, 0.27, 0.29) * smoothstep(0.74, 1.0, churn) * (0.16 + 0.84 * day);
    }
    if abs(in.uv.x - 86740.5) < 1.0 && terrain.cave_reveal.y < 0.5 {
        // Map-local coordinates keep the reflected highlights stationary
        // under a moving camera. Only crests, never the gravel, heave.
        let t = mesh_view_bindings::globals.time * select(0.0, 1.396263402, terrain.water_motion.w > 0.0);
        let p = (surface.world_position.xz + terrain.water_enabled.zw) / max(terrain.water_enabled.y, 0.001);
        let crest = in.uv.x < 86740.5;
        let glint = 0.5 + 0.5 * sin(in.uv.y - t + dot(p, vec2<f32>(2.31, 3.43))
            + 0.54 * cos(t * 1.5 + dot(p, vec2<f32>(3.03, -2.47))));
        let light = smoothstep(0.52, 0.99, glint) * (0.18 + 0.82 * day);
        shaded *= select(0.76, 0.85, crest) + 0.23 * glint;
        shaded += vec3<f32>(0.7, 0.96, 1.0) * select(0.065, 0.24, crest) * light;
    }
    if in.uv.x >= 86711.5 && in.uv.x < 86725.5 && terrain.cave_reveal.y < 0.5 {
        // One moving light field falls across both Pokémon and the planted
        // gravel. Keep color in the darks and protect the small eye glints.
        let t = mesh_view_bindings::globals.time * select(0.0, 0.523598776, terrain.water_motion.w > 0.0);
        let p = surface.world_position.xyz / max(terrain.water_enabled.y, 0.001);
        let q = p.xz + p.y * vec2<f32>(0.08, -0.22);
        let a = dot(q, vec2<f32>(3.05, 3.65)) + t;
        let b = dot(q, vec2<f32>(-4.8, 2.73)) - t;
        let k = dot(q, vec2<f32>(1.76, -4.3)) + 2.0 * t;
        let focus = pow(max(0.0, 1.0 - abs(sin(a + sin(k)) + sin(b + sin(a)))), 4.0);
        let bed = in.uv.x > 86724.5;
        let fill = surface.material.base_color.rgb * vec3<f32>(0.23, 0.39, 0.44);
        let facing = 0.23 + 0.77 * max(surface.world_normal.y, 0.0);
        shaded += fill * (select(0.65, 0.35, bed) + facing * focus * select(0.66, 1.46, bed));
    }
    if terrain.beacon.w > 0.0 {
        // Two opposite ports project the same direction as the rotating
        // carriage. Use world displacements so the sweep stays on the room
        // through a camera scroll. Let some light spill down onto the deck.
        let angle = mesh_view_bindings::globals.time * terrain.beacon.z;
        let axis = vec2<f32>(-sin(angle), cos(angle));
        let q = (surface.world_position.xz - terrain.beacon.xy) / terrain.beacon.w;
        let r = max(0.05, length(q));
        let distance = abs(surface.world_position.y / terrain.beacon.w - 1.0);
        let along = clamp(abs(dot(axis, q)) / r, 0.0, 1.0);
        let shaft = smoothstep(0.86, 0.996, along) * exp(-distance * 4.5);
        let spill = smoothstep(0.66, 1.0, along) * max(0.0, surface.world_normal.y);
        let facing = clamp(dot(surface.world_normal.xz, -q / r), 0.0, 1.0);
        let flux = (shaft * (0.12 + 0.56 * facing) + spill * 0.17)
            * smoothstep(0.74, 1.65, r) * (1.0 - smoothstep(4.0, 10.0, r));
        shaded += (surface.material.base_color.rgb + vec3<f32>(0.19)) * vec3<f32>(1.0, 0.79, 0.47) * flux;
    } else if terrain.beacon.w < -1.0 && day < 0.94 {
        // The two lenses graze the water and shore. Start beyond the tower
        // and fade smoothly at the horizon. No change to the daylight atlas.
        let q = (surface.world_position.xz - terrain.beacon.xy) / -terrain.beacon.w;
        let r = max(0.05, length(q));
        let angle = mesh_view_bindings::globals.time * terrain.beacon.z;
        let alignment = abs(dot(vec2<f32>(-sin(angle), cos(angle)), q / r));
        let fan = smoothstep(0.967, 0.999, alignment);
        let range_fade = smoothstep(0.69, 1.88, r) * (1.0 - smoothstep(4.0, 8.0, r));
        let facing = max(surface.world_normal.y * 0.56, dot(surface.world_normal.xz, -q / r));
        let energy = fan * range_fade * max(0.0, facing) * (1.0 - smoothstep(0.0, 0.94, day));
        shaded += (surface.material.base_color.rgb + vec3<f32>(0.22)) * vec3<f32>(0.71, 0.54, 0.32) * energy;
    }
    if abs(in.uv.x - 86731.0) < 0.5 {
        let glint = reflect(-surface.V, surface.world_normal);
        let pane = max(0.0, dot(glint, normalize(vec3<f32>(-0.46, 0.39, 0.82))));
        let grazing = 1.0 - clamp(abs(dot(surface.V, surface.world_normal)), 0.0, 1.0);
        shaded += vec3<f32>(0.53, 0.86, 0.95) * (0.78 * pow(pane, 16.0) + 0.19 * grazing * grazing);
        if terrain.beacon.w != 0.0 {
            shaded += surface.material.base_color.rgb * vec3<f32>(0.58, 0.46, 0.32);
        }
    }
    if abs(in.uv.x - 86732.0) < 0.5 {
        let aperture = pow(clamp(dot(surface.V, surface.world_normal), 0.0, 1.0), 5.0);
        shaded = select(shaded * vec3<f32>(0.18, 0.33, 0.42),
            shaded + vec3<f32>(1.0, 0.78, 0.35) * (1.27 + 1.86 * aperture), terrain.beacon.w != 0.0);
    }
    if abs(in.uv.x - 86734.0) < 0.5 {
        shaded = select(vec3<f32>(0.98, 0.19, 0.027), vec3<f32>(0.17, 1.21, 0.78), terrain.beacon.w != 0.0);
    }
    if abs(in.uv.x - 86703.0) < 0.5 {
        // Expose the landscape for outdoor light, independent of the
        // shadows cast by the sash. Keep some reflected room colour.
        let paint = surface.material.base_color.rgb;
        let glow = clamp(in.uv.y, 0.0, 1.0);
        let daylight = paint * (0.76 + 0.52 * glow);
        let night = paint * vec3<f32>(0.14, 0.26, 0.46)
            + paint * smoothstep(0.8, 1.0, glow) * 0.6;
        shaded = mix(shaded, mix(night, daylight, day), 0.79);
    }
    if abs(in.uv.x - 86704.0) < 0.5 && terrain.cave_reveal.y < 0.5 {
        var intensity = 0.77;
        if terrain.water_motion.w > 0.0 {
            let age = fract(mesh_view_bindings::globals.time * 0.42857143 - in.uv.y * 0.87);
            let sweep = smoothstep(0.0, 0.035, age) * exp(-8.0 * age);
            intensity = 0.38 + 1.34 * sweep;
        }
        shaded += surface.material.base_color.rgb * intensity;
    }
    if abs(in.uv.x - 86748.0) < 0.5 && terrain.cave_reveal.y < 0.5 {
        shaded += surface.material.base_color.rgb * (0.28 + day * 0.43);
    }
    if abs(in.uv.x - 86743.0) < 0.5 && terrain.cave_reveal.y < 0.5 {
        // A slow cascade across the empty manor's leaded glass at dusk.
        var echo = 0.22;
        if terrain.sun_plane.w > 0.0 {
            let phase = mesh_view_bindings::globals.time * 0.52359878 - in.uv.y * 0.24166;
            echo = pow(0.5 + 0.5 * cos(phase), 6.0);
        }
        let glow = 0.24 + (1.0 - day) * (0.34 + 0.62 * echo);
        shaded += surface.material.base_color.rgb * glow;
    }
    if abs(in.uv.x - 86700.0) < 0.5 && terrain.cave_reveal.y < 0.5 {
        var glow = min(abs(in.uv.y), 2.0);
        if in.uv.y < 0.0 && terrain.water_motion.w > 0.0 {
            // Propagate small changes upward through each open fire. Keep
            // the clock independent of gameplay and still for reduced motion.
            let t = mesh_view_bindings::globals.time;
            let p = surface.world_position.xyz / max(terrain.water_enabled.y, 0.001);
            let roll = sin(7.33038286 * t - p.y * 4.3 + p.x * 6.5 + p.z * 0.67);
            let lift = sin(11.51917306 * t - p.y * 7.0 + p.x * 1.61 + roll);
            glow *= 0.99 + 0.14 * roll + 0.083 * lift;
        }
        shaded += surface.material.base_color.rgb * glow;
    }
    if terrain.cave_reveal.y < 0.5 {
        if mineral_film > 0.0 {
            // Borrow the light already incident on this surface. A vein
            // behind a dark pillar cannot turn into its own light source.
            let n = surface.world_normal;
            let bounce = reflect(-surface.V, n);
            let strip = max(dot(bounce, normalize(vec3<f32>(-0.26, 0.62, -0.75))), 0.0);
            let glancing = 1.0 - clamp(abs(dot(n, surface.V)), 0.0, 1.0);
            let lobe = 0.16 + pow(strip, 9.0) * 0.32 + pow(glancing, 3.0) * 0.43;
            let tint = mix(shaded, vec3<f32>(dot(shaded, vec3<f32>(0.21, 0.71, 0.08))), 0.48);
            shaded += tint * vec3<f32>(0.84, 1.03, 1.22) * mineral_film * lobe;
        }
        let facet = abs(in.uv.x - 86702.0) < 0.5;
        let floor_ice = in.uv.x > 90000.0 && round(in.uv.y / 100000.0) == 8.0
            && terrain.cave_reveal.z < -0.5;
        if facet || floor_ice {
            let normal = surface.world_normal;
            let grazing = 1.0 - clamp(abs(dot(normal, surface.V)), 0.0, 1.0);
            let bounce = reflect(-surface.V, normal);
            let facing_ice = max(dot(bounce, normalize(vec3<f32>(-0.36, 0.72, -0.57))), 0.0);
            let soft = pow(facing_ice, 12.0);
            let glint = pow(facing_ice, 91.0);
            let rim = pow(grazing, 3.0);
            let tint = mix(vec3<f32>(0.23, 0.68, 0.94), vec3<f32>(0.80, 0.96, 1.0), soft);
            let throughput = select(0.38, 1.0, facet);

            shaded += (tint * (rim * 0.21 + glint * 0.24 + soft * 0.08)
                + surface.material.base_color.rgb * 0.21) * throughput;
        }
    }
}
    // Include props without a terrain grid. Leave local emission, distance
    // haze and palette fades independent of the shape lighting.
    if terrain.guide_survey.x < 0.5 && directional_energy > 0.0 {
        let glossy = town_glass || water_reflection.w > 0.5 || frozen_platform || spoon_finish >= 1.0;
        shaded = cel_paint(shaded, corner.xyz, sun_direction, normal_footprint, select(1.0, 0.0, glossy));
@if(VOXEL_MATERIAL_LIGHTING && VOXEL_HDR && DEPTH_PREPASS && NORMAL_PREPASS && !MULTISAMPLED && !PREPASS_PIPELINE) {
        if water_reflection.w < 0.5 && group_opacity > 0.99 {
            let weight = select(select(0.70, 0.54, foliage), 0.32, contact_grass);
            shaded *= 1.0 - weight * contour(in.position, slope);
        }
}
    }
    if terrain.city_night.z > 0.5 {
        // Source-authenticated indoor luminaires: directional incidence and
        // finite soft falloff evaluated at the actual fragment, not painted
        // vertex brightness or a screen-space gradient. The original baked
        // contact shadow and material pigment remain below the light spill.
        let manor = terrain.city_night.z < 1.5;
        shaded *= select(vec3<f32>(0.87,0.90,0.94),vec3<f32>(0.68,0.72,0.80),manor);
        var lamp_light = vec3<f32>(0.0);
        var reflected_light = vec3<f32>(0.0);
        let count = min(u32(terrain.city_night.y),32u);
        for (var i=0u; i<count; i+=1u) {
            let lamp=terrain.city_windows[i];
            if lamp.w<=0.0 {continue;}
            let kind=terrain.city_window_planes[i];
            let delta=lamp.xyz-surface.world_position.xyz;
            let distance=length(delta);
            if distance>=lamp.w {continue;}
            let incoming=delta/max(distance,0.001);
            let incidence=max(dot(surface.world_normal,incoming),0.0);
            // Area glass is north-facing in source space; do not cast its
            // highlight behind the wall. Candelabra emit into both sides.
            let front=select(1.0,smoothstep(0.0,lamp.w*0.20,-delta.z),kind.w>1.5);
            let falloff=1.0-smoothstep(lamp.w*0.08,lamp.w,distance);
            let energy=falloff*falloff*front;
            let power=select(0.72,0.94,kind.w<1.5);
            lamp_light+=kind.rgb*(energy*power*(0.20+0.80*incidence));
            let half_dir=normalize(incoming+surface.V+vec3<f32>(0.0,0.0001,0.0));
            reflected_light+=kind.rgb*(energy*incidence*0.07*pow(max(dot(surface.world_normal,half_dir),0.0),18.0));
        }
        shaded+=surface.material.base_color.rgb*lamp_light/(vec3<f32>(1.0)+lamp_light*0.75);
        shaded+=min(reflected_light,vec3<f32>(0.10));
    } else if terrain.city_night.x > 0.0 {
        // Integrate the actual finite luminous pane over the receiving
        // hemisphere. Area emitters have a bounded near field and a broad,
        // naturally soft falloff, rather than point or spotlight hotspots.
        let identity=mat3x3<f32>(vec3<f32>(1.0,0.0,0.0),vec3<f32>(0.0,1.0,0.0),vec3<f32>(0.0,0.0,1.0));
        var window_light=0.0;
        var glints = 0.0;
        let lake = terrain.sun_plane.z > 0.0 && wind_water && water_reflection.w > 0.5;
        let reflected = reflect(-surface.V, select(water_normal,film_normal,film > 0.0));
        let window_count = min(u32(terrain.city_night.y), 32u);
        for (var i=0u; i<window_count; i+=1u) {
            let window=terrain.city_windows[i];
            if window.w<=0.0 {continue;}
            let plane=terrain.city_window_planes[i];
            let delta=surface.world_position.xyz-window.xyz;
            let reach=96.0+2.0*max(window.w,plane.w);
            let distance=length(delta);
            // Project the luminous rectangle onto shallow standing water.
            // Break the edge with the same optical normal as the sky and
            // use ray distance to spread the reflected pane on rough asphalt.
            if film > 0.0 && delta.y < 0.0 && distance < reach && dot(delta,plane.xyz)>0.0 {
                let incidence = -dot(reflected,plane.xyz);
                if incidence > 0.015 {
                    let travel = dot(delta,plane.xyz)/incidence;
                    let miss = delta + reflected*travel;
                    let blur = vec2<f32>(0.13,0.29)*travel*(1.0-0.61*film);
                    let extent = max(vec2<f32>(0.5),vec2<f32>(window.w,plane.w)+blur);
                    let offset = vec2<f32>(length(miss.xz),miss.y)/extent;
                    let spec = 1.0-smoothstep(0.36,2.25,dot(offset,offset));
                    let angle = 1.0-smoothstep(0.18,0.96,surface.V.y);
                    glints += spec*film*(0.21+0.79*angle)*(1.0-smoothstep(0.52*reach,reach,travel));
                }
            }
            // Reflect only real illuminated panes above this body of
            // water. Roughness spreads each reflection primarily along
            // the wave train, leaving narrow broken ribbons of light.
            if lake && delta.y < 0.0 && distance < reach * 2.0 && dot(delta,plane.xyz)>0.0 {
                let miss = delta + reflected * distance;
                let spread = vec2<f32>(window.w, plane.w) + distance * vec2<f32>(0.026,0.136);
                let deviation = vec2<f32>(length(miss.xz), miss.y) / spread;
                let fresnel = 1.0 - smoothstep(0.35, 0.96, surface.V.y);
                glints += fresnel * (1.0 - smoothstep(0.0, 3.0, dot(deviation, deviation)))
                    * (1.0 - smoothstep(reach, 2.0 * reach, distance));
            }
            if dot(delta,plane.xyz)<=0.0 || distance>=reach {continue;}
            let right=cross(plane.xyz,vec3<f32>(0.0,1.0,0.0))*window.w;
            let up=vec3<f32>(0.0,plane.w,0.0);
            let corners=array<vec3<f32>,4>(window.xyz+right-up,window.xyz-right-up,
                window.xyz-right+up,window.xyz+right+up);
            let irradiance=max(ltc_integrate_quad(surface.world_normal,surface.V,
                surface.world_position.xyz,identity,corners),0.0);
            window_light+=irradiance*(1.0-smoothstep(reach*0.45,reach,distance));
        }
        let country = terrain.city_night.w;
        let warmth = mix(vec3<f32>(1.0,0.72,0.36),vec3<f32>(1.0,0.51,0.18),country);
        let bounce = window_light / (1.0 + (6.0 - country) * window_light);
        shaded += surface.material.base_color.rgb * warmth
            * (bounce * (6.0 + 10.0 * country) * terrain.city_night.x);
        shaded += vec3<f32>(0.94,0.46,0.15) * (glints / (1.0 + glints)) * terrain.city_night.x;
@if(VERTEX_UVS_A) {
        let fair_ride_lamp = abs(in.uv.x-86501.0)<0.5 || abs(in.uv.x-86503.0)<0.5;
        let fair_ride_surface = in.uv.x>=86499.5 && in.uv.x<86503.5;
        let city_role = select(select(in.uv.y-1248.0,-1.0,fair_ride_surface),2.0,fair_ride_lamp);
        if (city_role >= 0.0 && city_role <= 3.0) || city_source_window || luminous_glass {
            // Emission is independent of moonlight, cast shade and camera.
            // Keep a shallow edge/face response so panes retain their volume.
            var glow = vec3<f32>(1.0, 0.58, 0.19);
            if city_role > 0.5 && city_role <= 3.0 { glow = max(surface.material.base_color.rgb * 2.4,
                vec3<f32>(0.18, 0.10, 0.035)); }
            if city_role > 2.5 && city_role <= 3.0 { glow = vec3<f32>(1.0, 0.055, 0.018); }
@if(VOXEL_MATERIAL_LIGHTING && VOXEL_HDR) {
            // Actual light energy above one allows the HDR camera to bloom
            // luminous panes without scattering daylight plaster or the UI.
            glow *= 2.2;
}
            let pane_detail = clamp(dot(surface.material.base_color.rgb,
                vec3<f32>(0.25, 0.60, 0.15)), 0.0, 1.0);
            let glass_depth = 0.78 + 0.18 * pane_detail + 0.04 * abs(surface.world_normal.z);
            shaded = mix(shaded, glow * glass_depth,
                terrain.city_night.x);
        }
}
    }
    // Small props and field actors can have no terrain grid. They still
    // share the skyline of the world that surrounds them.
    if outdoors {
        let lake_surface = wind_water && water_reflection.w > 0.5;
        shaded = outdoor_distance(shaded, surface.world_position, sun_gain, lake_surface);
        // Past Superior's last registered source cell the flat apron runs
        // another 96 cells. Dissolve only that continuation into the moving
        // reflection on the sky dome before its square edge enters view.
        if lake_surface && terrain.water_deep.w > 3.5 && terrain.water_style.w > 0.5
            && terrain.guide_survey.x < 0.5 && terrain.sun_plane.z > 0.0
            && min(terrain.water_bounds.z, terrain.water_bounds.w) > 0.0 {
            let map = (surface.world_position.xz + terrain.water_enabled.zw) * terrain.sun_plane.z;
            let corner = terrain.water_bounds.xy;
            let offset = map - clamp(map, corner, corner + terrain.water_bounds.zw);
            let span = length(offset);
            if span > 10.0 {
                let day_mix = smoothstep(0.16, 0.97, sun_gain);
                let ridge = mix(vec3<f32>(0.009, 0.017, 0.043), vec3<f32>(0.086, 0.187, 0.237), day_mix);
                shaded = mix(shaded, ridge, smoothstep(10.0, 79.0, span) * 0.79);
                let coverage = fract(52.9829189 * fract(dot(floor(in.position.xy), vec2<f32>(0.06711056, 0.00583715))));
                if coverage < smoothstep(32.0, 91.0, span) { discard; }
            }
        }
    }
    let darkened = mix(shaded, vec3<f32>(0.0), clamp(terrain.cutaway.fade.y, 0.0, 1.0));
    let palette_color = mix(darkened, vec3<f32>(1.0), clamp(terrain.cutaway.fade.z, 0.0, 1.0));
    var out: SurfaceOutput;
@if(VOXEL_DISTANT) {
    let projected = mesh_view_bindings::view.clip_from_world * surface.world_position;
    out.depth = clamp(projected.z / projected.w,0.0,1.0);
}
    let opacity = select(surface.material.base_color.a * group_opacity, 1.0, masked_cutaway);
    out.color = vec4<f32>(palette_color, opacity);
    out.color = main_pass_post_lighting_processing(surface, out.color);
    // The classic dark map palette conceals terrain until Flash, while
    // actor materials (reveal.x == 0) retain their visible source colors.
    // Apply after sky fill and post-processing so neither can reveal a map.
    if terrain.cave_reveal.x > 0.5 && terrain.cave_reveal.y > 0.5 {
        out.color = vec4<f32>(0.0, 0.0, 0.0, out.color.a);
    }
    return out;
}
}
}
